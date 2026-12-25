use crate::graph::{Error, Graph};

/// Chỉ xem các bài mới nhất, bài cũ hiếm khi có bình luận mới.
const RECENT_POSTS: usize = 10;
/// Chặn việc like hàng nghìn bình luận cũ trong lần chạy đầu. Phần còn lại để lần sau.
const MAX_LIKES: usize = 50;

/// Like các bình luận chưa like. `dry_run` chỉ in ra, không gửi gì lên Facebook.
pub fn run(graph: &Graph, page: &str, dry_run: bool) -> Result<(), String> {
    let mut liked = 0;
    let mut failed = 0;
    let posts = graph
        .posts(page, RECENT_POSTS)
        .map_err(|error| error.to_string())?;
    'posts: for post in &posts {
        let comments = graph
            .comments(&post.id)
            .map_err(|error| error.to_string())?;
        for comment in comments.iter().filter(|comment| !comment.user_likes) {
            if liked + failed == MAX_LIKES {
                println!("Đã đủ {MAX_LIKES} bình luận cho một lần chạy, phần còn lại để lần sau.");
                break 'posts;
            }
            let result = if dry_run {
                Ok(())
            } else {
                graph.like(&comment.id)
            };
            match result {
                Ok(()) => {
                    liked += 1;
                    let action = if dry_run { "Sẽ like" } else { "Đã like" };
                    // {:?} để ký tự điều khiển trong bình luận không chạy trên Terminal.
                    let text: String = comment.message.chars().take(60).collect();
                    println!("{action} {}: {text:?}", comment.id);
                }
                Err(Error::Rejected(message)) => {
                    failed += 1;
                    eprintln!("Bỏ qua {}: {message}", comment.id);
                }
                Err(error) => return Err(format!("{error} (đã like {liked} bình luận)")),
            }
        }
    }
    let summary = if dry_run {
        "Chạy thử, sẽ like"
    } else {
        "Xong, đã like"
    };
    println!("{summary} {liked} bình luận trong {} bài.", posts.len());
    if failed > 0 {
        return Err(format!("không like được {failed} bình luận"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;

    const TOKEN: &str = "token-bi-mat";

    /// Câu trả lời riêng cho một yêu cầu, hoặc `None` để trả lời bình thường.
    type Answer = fn(&str) -> Option<String>;

    /// Facebook giả lập: nhớ mọi yêu cầu và những bình luận đã like.
    #[derive(Default)]
    struct Facebook {
        requests: Vec<String>,
        liked: BTreeSet<String>,
    }

    fn start(answer: Answer) -> (Graph, Arc<Mutex<Facebook>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let facebook = Arc::new(Mutex::new(Facebook::default()));
        let shared = Arc::clone(&facebook);
        let authorization = format!("authorization: Bearer {TOKEN}");
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let lines: Vec<String> = BufReader::new(&stream)
                    .lines()
                    .map(Result::unwrap)
                    .take_while(|line| !line.is_empty())
                    .collect();
                assert!(
                    lines
                        .iter()
                        .any(|line| line.eq_ignore_ascii_case(&authorization))
                );
                let request = lines[0].trim_end_matches(" HTTP/1.1").to_string();
                let mut facebook = shared.lock().unwrap();
                let body = answer(&request).unwrap_or_else(|| facebook.reply(&request));
                facebook.requests.push(request);
                let status = if body.contains("\"error\"") { 400 } else { 200 };
                write!(
                    stream,
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (Graph::new(&server, TOKEN), facebook)
    }

    fn error(code: i64) -> Option<String> {
        Some(format!(
            r#"{{"error": {{"code": {code}, "message": "lý do"}}}}"#
        ))
    }

    impl Facebook {
        /// Một bài, ba bình luận chia làm hai trang, bình luận `b` đã like từ trước.
        fn reply(&mut self, request: &str) -> String {
            let comment = |id: &str| {
                let liked = id == "b" || self.liked.contains(id);
                format!(r#"{{"id": "{id}", "message": "xin chào", "user_likes": {liked}}}"#)
            };
            if request.starts_with("GET /1/posts?") {
                return r#"{"data": [{"id": "1_2"}]}"#.into();
            }
            if request.starts_with("GET /1_2/comments?") {
                let (comments, paging) = if request.contains("after=trang2") {
                    // Trang cuối vẫn có cursors nhưng không có next.
                    (comment("c"), r#"{"cursors": {"after": "het"}}"#)
                } else {
                    (
                        format!("{}, {}", comment("a"), comment("b")),
                        r#"{"cursors": {"after": "trang2"}, "next": "x"}"#,
                    )
                };
                return format!(r#"{{"data": [{comments}], "paging": {paging}}}"#);
            }
            let id = request
                .strip_prefix("POST /")
                .and_then(|rest| rest.strip_suffix("/likes"))
                .unwrap_or_else(|| panic!("yêu cầu lạ: {request}"));
            self.liked.insert(id.to_string());
            r#"{"success": true}"#.into()
        }

        fn likes(&self) -> Vec<&str> {
            self.requests
                .iter()
                .filter(|request| request.starts_with("POST"))
                .map(String::as_str)
                .collect()
        }
    }

    #[test]
    fn only_new_comments_are_liked_and_only_once() {
        let (graph, facebook) = start(|_| None);
        run(&graph, "1", false).unwrap();
        run(&graph, "1", false).unwrap();
        let facebook = facebook.lock().unwrap();
        assert_eq!(facebook.likes(), ["POST /a/likes", "POST /c/likes"]);
        assert!(!facebook.requests.concat().contains(TOKEN));
    }

    #[test]
    fn a_dry_run_sends_no_likes() {
        let (graph, facebook) = start(|_| None);
        run(&graph, "1", true).unwrap();
        let facebook = facebook.lock().unwrap();
        assert_eq!(facebook.requests.len(), 3);
        assert!(facebook.likes().is_empty());
    }

    #[test]
    fn a_deleted_comment_does_not_stop_the_others() {
        let (graph, facebook) = start(|request| {
            if request == "POST /a/likes" {
                error(100)
            } else {
                None
            }
        });
        let message = run(&graph, "1", false).unwrap_err();
        assert_eq!(message, "không like được 1 bình luận");
        let facebook = facebook.lock().unwrap();
        assert_eq!(facebook.likes(), ["POST /a/likes", "POST /c/likes"]);
    }

    #[test]
    fn rate_limits_stop_the_run_at_once() {
        let (graph, facebook) = start(|request| {
            if request.starts_with("POST") {
                error(32)
            } else {
                None
            }
        });
        let message = run(&graph, "1", false).unwrap_err();
        assert!(message.contains("quá nhiều"), "{message}");
        assert_eq!(facebook.lock().unwrap().likes().len(), 1);
    }

    #[test]
    fn one_run_never_likes_more_than_the_maximum() {
        let (graph, facebook) = start(|request| {
            request.starts_with("GET /1_2/comments").then(|| {
                let comments = vec![r#"{"id": "z", "user_likes": false}"#; MAX_LIKES + 5];
                format!(r#"{{"data": [{}]}}"#, comments.join(","))
            })
        });
        run(&graph, "1", false).unwrap();
        assert_eq!(facebook.lock().unwrap().likes().len(), MAX_LIKES);
    }

    #[test]
    fn problems_are_explained_without_showing_the_token() {
        let cases: [(Answer, &str); 3] = [
            (|_| error(190), "hết hạn"),
            (|_| error(200), "thiếu quyền"),
            (|_| Some("<html>".into()), "dữ liệu lạ"),
        ];
        let mut messages = Vec::new();
        for (answer, expected) in cases {
            let message = run(&start(answer).0, "1", false).unwrap_err();
            messages.push((message, expected));
        }
        let nobody = Graph::new("http://127.0.0.1:1", TOKEN);
        messages.push((run(&nobody, "1", false).unwrap_err(), "không gọi được"));
        for (message, expected) in messages {
            assert!(message.contains(expected), "{message}");
            assert!(!message.contains(TOKEN));
        }
    }
}
