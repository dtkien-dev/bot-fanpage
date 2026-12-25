# Bot like bình luận trên Fanpage

**Mục tiêu:** tự like bình luận mới trên Fanpage bạn quản lý, qua Graph API chính thức.

**Học được:** gọi HTTP, đọc JSON, xử lý lỗi mạng, giữ bí mật token.

**Folder code:** `~/source-code/bot-fanpage`

**Thư viện:** `ureq`, `serde`, `serde_json`.

**Vì sao không dùng Rattle:** chưa thấy thư viện TLS/HTTP dùng ngay trong repo Rattle.

## Các bước

1. Tạo app trên developers.facebook.com, xin `pages_show_list`, `pages_read_engagement`, `pages_read_user_content`, `pages_manage_engagement`. Đối chiếu tên quyền với tài liệu Meta hiện tại.
2. Thử bằng Graph API Explorer trước khi viết code:
   - `GET /{page-id}/posts`
   - `GET /{post-id}/comments?fields=id,message,user_likes`
   - `POST /{comment-id}/likes`
3. Viết luồng: lấy bài gần đây → lấy hết các trang bình luận → bỏ qua mục đã like → like → ghi log.
4. Thêm `--dry-run`: chỉ in ra, không like.
5. Token hết hạn, thiếu quyền hoặc chạm giới hạn tần suất: báo rõ và dừng.
6. Chạy định kỳ bằng `launchd` hoặc `cron`, 5-10 phút một lần.

## Kiểm tra

- Test hàm chọn bình luận: đã like thì bỏ qua, chưa like thì chọn.
- `--dry-run` không gửi yêu cầu POST nào.
- Chạy thật trên một bài thử nghiệm, lần chạy thứ hai không like thêm gì.

## An toàn

- Token để trong biến môi trường, không ghi vào code, log hay Git.
- Chỉ dùng cho Page mình quản lý, không dùng tài khoản cá nhân hay nick ảo.

**Chưa làm:** webhook, nhiều Page, giao diện. Phục vụ Page của người khác thì cần App Review.
