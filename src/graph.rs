//! Gọi Graph API của Facebook.

use std::fmt;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use ureq::http::Response;
use ureq::{Agent, Body};

pub struct Graph {
    agent: Agent,
    server: String,
    /// Gửi qua header, không đặt trong URL, để token không lọt vào log hay thông báo lỗi.
    authorization: String,
}

#[derive(Deserialize)]
pub struct Post {
    pub id: String,
}

#[derive(Deserialize)]
pub struct Comment {
    pub id: String,
    #[serde(default)]
    pub message: String,
    /// Page này đã like chưa.
    pub user_likes: bool,
}

#[derive(Deserialize)]
struct List<T> {
    data: Vec<T>,
    paging: Option<Paging>,
}

#[derive(Deserialize)]
struct Paging {
    cursors: Option<Cursors>,
    next: Option<String>,
}

#[derive(Deserialize)]
struct Cursors {
    after: String,
}

#[derive(Deserialize)]
struct Failed {
    error: Reason,
}

#[derive(Deserialize)]
struct Reason {
    code: i64,
    message: String,
}

pub enum Error {
    Token,
    Permission(String),
    RateLimit,
    /// Facebook từ chối riêng yêu cầu này, ví dụ bình luận vừa bị xóa.
    Rejected(String),
    /// Không gọi được hoặc câu trả lời không đọc được.
    Connection(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Token => write!(f, "token sai hoặc đã hết hạn, hãy tạo token mới"),
            Self::Permission(message) => write!(f, "token thiếu quyền: {message}"),
            Self::RateLimit => write!(f, "gọi Facebook quá nhiều, hãy chờ ít nhất một giờ"),
            Self::Rejected(message) => write!(f, "Facebook từ chối: {message}"),
            Self::Connection(message) => write!(f, "không gọi được Facebook: {message}"),
        }
    }
}

impl Graph {
    pub fn new(server: &str, token: &str) -> Self {
        let agent = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            // Facebook giải thích lỗi trong nội dung trả về, nên tự đọc thay vì dừng ở mã HTTP.
            .http_status_as_error(false)
            .max_redirects(0)
            .build()
            .into();
        Self {
            agent,
            server: server.to_string(),
            authorization: format!("Bearer {token}"),
        }
    }

    /// Các bài mới nhất.
    pub fn posts(&self, page: &str, limit: usize) -> Result<Vec<Post>, Error> {
        let url = format!("{}/{page}/posts?fields=id&limit={limit}", self.server);
        Ok(self.get::<List<Post>>(&url, None)?.data)
    }

    /// Mọi bình luận trực tiếp dưới bài, đọc hết các trang.
    pub fn comments(&self, post: &str) -> Result<Vec<Comment>, Error> {
        let url = format!(
            "{}/{post}/comments?fields=id,message,user_likes&limit=100",
            self.server
        );
        let mut comments = Vec::new();
        let mut after = None;
        loop {
            let page: List<Comment> = self.get(&url, after.as_deref())?;
            comments.extend(page.data);
            // Không mở thẳng `next` vì trong đó có token.
            let next = match page.paging {
                Some(Paging {
                    cursors: Some(cursors),
                    next: Some(_),
                }) => Some(cursors.after),
                _ => None,
            };
            if next.is_none() || next == after {
                return Ok(comments);
            }
            after = next;
        }
    }

    pub fn like(&self, comment: &str) -> Result<(), Error> {
        let response = self
            .agent
            .post(format!("{}/{comment}/likes", self.server))
            .header("Authorization", &self.authorization)
            .send_empty();
        read::<serde_json::Value>(response).map(|_| ())
    }

    fn get<T: DeserializeOwned>(&self, url: &str, after: Option<&str>) -> Result<T, Error> {
        let mut request = self
            .agent
            .get(url)
            .header("Authorization", &self.authorization);
        if let Some(after) = after {
            request = request.query("after", after);
        }
        read(request.call())
    }
}

fn read<T: DeserializeOwned>(response: Result<Response<Body>, ureq::Error>) -> Result<T, Error> {
    let connection = |error: ureq::Error| Error::Connection(error.to_string());
    let mut response = response.map_err(connection)?;
    let status = response.status();
    let body = response.body_mut().read_to_string().map_err(connection)?;
    if let Ok(Failed { error }) = serde_json::from_str(&body) {
        return Err(match error.code {
            102 | 190 => Error::Token,
            10 | 200..=299 => Error::Permission(error.message),
            4 | 17 | 32 | 613 | 80000..=80099 => Error::RateLimit,
            _ => Error::Rejected(error.message),
        });
    }
    if !status.is_success() {
        return Err(Error::Connection(format!("mã HTTP {status}")));
    }
    serde_json::from_str(&body).map_err(|error| Error::Connection(format!("dữ liệu lạ: {error}")))
}
