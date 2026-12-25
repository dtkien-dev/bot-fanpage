# Bot like bình luận trên Fanpage

Tự like bình luận mới trên Fanpage bạn quản lý, qua Graph API chính thức của Facebook.

Đây là dự án học Rust: gọi HTTP, đọc JSON, xử lý lỗi mạng và giữ bí mật token.

**Chưa chạy với Fanpage thật.** Code mới được thử với một máy chủ giả lập Facebook.

## Chuẩn bị

1. Có một Fanpage do bạn quản lý. Nên tạo một Page riêng để thử.
2. Tạo app trên [developers.facebook.com](https://developers.facebook.com).
3. Mở [Graph API Explorer](https://developers.facebook.com/tools/explorer), chọn app đó và xin các quyền `pages_show_list`, `pages_read_engagement`, `pages_read_user_content`, `pages_manage_engagement`.
4. Chọn Page ở mục User or Page để lấy **Page access token**. Token lấy ở đây chỉ dùng được trong thời gian ngắn.
5. Gửi yêu cầu `me?fields=id,name` trong Explorer để lấy ID của Page.

## Chạy

Đã thử biên dịch với Rust 1.101 trên macOS. Chạy trong Terminal, thay `123456` bằng ID của Page:

```sh
export FB_PAGE_ID=123456
read -s FB_PAGE_TOKEN && export FB_PAGE_TOKEN
```

Sau dòng thứ hai, dán token rồi nhấn Enter. Token không hiện trên màn hình và không lưu vào lịch sử lệnh.

Chạy thử trước, chỉ in ra bình luận sẽ like:

```sh
cargo run -- --dry-run
```

Đúng như ý thì like thật:

```sh
cargo run
```

Chạy lại mỗi 10 phút, nhấn Ctrl+C để dừng. Vòng lặp tự dừng khi có lỗi:

```sh
while cargo run; do sleep 600; done
```

## Cách hoạt động

- Xem 10 bài mới nhất và các bình luận trực tiếp dưới bài. Không xem câu trả lời bên trong bình luận.
- Bỏ qua bình luận Page đã like, nên chạy lại không like trùng.
- Mỗi lần chạy like tối đa 50 bình luận, phần còn lại để lần sau.
- Token hết hạn, thiếu quyền hoặc gọi quá nhiều thì báo rõ và dừng ngay.
- Bình luận bị Facebook từ chối, ví dụ vừa bị xóa, thì bỏ qua và làm tiếp.

## An toàn

- Không ghi token vào code, Git hay gửi cho người khác. Ai có token thì điều khiển được Page.
- Chỉ dùng cho Page mình quản lý. Không dùng tài khoản cá nhân hay nick ảo.

**Chưa làm:** webhook, nhiều Page, giao diện. Phục vụ Page của người khác thì cần App Review của Meta.

## Test

`cargo test`
