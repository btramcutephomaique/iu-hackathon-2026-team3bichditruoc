#pragma once
// Thay file đích bằng file tạm đã ghi xong, an toàn trên cả Windows và POSIX.
// (Phiên 5, Bước 0: bản gốc dùng std::rename, trên Windows rename không ghi đè file
// đã tồn tại nên solver ra n = 0. Ở đây: POSIX rename() vốn ghi đè nguyên tử;
// Windows dùng MoveFileExA(MOVEFILE_REPLACE_EXISTING), không có lúc file đích biến mất.)
// Nếu ghi lỗi (fp lỗi, fclose lỗi) thì xóa file tạm, giữ nguyên file đích cũ (vẫn hợp lệ).
#include <cstdio>
#include <string>

#ifdef _WIN32
extern "C" __declspec(dllimport) int __stdcall MoveFileExA(const char*, const char*, unsigned long);
#endif

// Đóng fp, rồi đưa tmp thành dst. Trả về true nếu thành công.
inline bool finish_atomic_write(FILE* fp, const std::string& tmp, const std::string& dst) {
    bool ok = !std::ferror(fp);
    if (std::fclose(fp) != 0) ok = false;
    if (!ok) {
        std::remove(tmp.c_str());
        return false;
    }
#ifdef _WIN32
    // 0x1 = MOVEFILE_REPLACE_EXISTING, 0x8 = MOVEFILE_WRITE_THROUGH
    ok = MoveFileExA(tmp.c_str(), dst.c_str(), 0x1 | 0x8) != 0;
#else
    ok = std::rename(tmp.c_str(), dst.c_str()) == 0;
#endif
    if (!ok) std::remove(tmp.c_str());
    return ok;
}
