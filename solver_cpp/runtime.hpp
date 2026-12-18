#pragma once
// S6 bước 1 (Claude viết): thông tin môi trường chạy cho block_solver.
//  - usable_cpus(): số CPU tiến trình thật sự được dùng (affinity; trên Linux thêm hạn mức cgroup v1/v2),
//    để không mở 64 luồng trong container 2 CPU;
//  - cpu_has_avx2(): CPU có AVX2 + FMA (chọn bản pole_loss lúc chạy, bản dựng không cần -march=native);
//  - process_cpu_s(): giờ CPU thật của tiến trình (user + kernel, mọi luồng). clock() trên Windows là giờ thật.
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <ctime>
#include <string>
#include <thread>

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#undef near  // windows.h định nghĩa near/far rỗng; block_solver có biến tên near
#undef far
#else
#include <sched.h>
#include <sys/resource.h>
#endif

namespace rt {

inline bool cpu_has_avx2() {
#if defined(__x86_64__) || defined(__i386__)
    __builtin_cpu_init();
    return __builtin_cpu_supports("avx2") && __builtin_cpu_supports("fma");
#else
    return false;
#endif
}

#ifndef _WIN32
// Hạn mức CPU của cgroup (làm tròn lên), 0 nếu không có.
inline int cgroup_cpu_limit() {
    double q = -1, p = -1;
    if (FILE* f = std::fopen("/sys/fs/cgroup/cpu.max", "r")) {  // v2: "max 100000" hoặc "200000 100000"
        char a[64] = {0};
        if (std::fscanf(f, "%63s %lf", a, &p) == 2 && std::string(a) != "max") q = std::atof(a);
        std::fclose(f);
    } else {
        if (FILE* f1 = std::fopen("/sys/fs/cgroup/cpu/cpu.cfs_quota_us", "r")) {
            if (std::fscanf(f1, "%lf", &q) != 1) q = -1;
            std::fclose(f1);
        }
        if (FILE* f2 = std::fopen("/sys/fs/cgroup/cpu/cpu.cfs_period_us", "r")) {
            if (std::fscanf(f2, "%lf", &p) != 1) p = -1;
            std::fclose(f2);
        }
    }
    if (q > 0 && p > 0) return std::max(1, (int)std::ceil(q / p));
    return 0;
}
#endif

inline int usable_cpus() {
    int n = (int)std::thread::hardware_concurrency();
#ifdef _WIN32
    DWORD_PTR pm = 0, sm = 0;
    if (GetProcessAffinityMask(GetCurrentProcess(), &pm, &sm) && pm) {
        int c = 0;
        for (DWORD_PTR x = pm; x; x &= x - 1) ++c;
        if (c > 0) n = n > 0 ? std::min(n, c) : c;
    }
#else
    cpu_set_t cs;
    CPU_ZERO(&cs);
    if (sched_getaffinity(0, sizeof(cs), &cs) == 0) {
        int c = CPU_COUNT(&cs);
        if (c > 0) n = n > 0 ? std::min(n, c) : c;
    }
    int lim = cgroup_cpu_limit();
    if (lim > 0) n = n > 0 ? std::min(n, lim) : lim;
#endif
    return std::max(1, n);
}

inline double process_cpu_s() {
#ifdef _WIN32
    FILETIME c, e, k, u;
    if (GetProcessTimes(GetCurrentProcess(), &c, &e, &k, &u)) {
        auto t = [](const FILETIME& f) { return ((double)f.dwHighDateTime * 4294967296.0 + f.dwLowDateTime) * 1e-7; };
        return t(k) + t(u);
    }
    return (double)std::clock() / CLOCKS_PER_SEC;
#else
    rusage r;
    if (getrusage(RUSAGE_SELF, &r) == 0)
        return r.ru_utime.tv_sec + r.ru_utime.tv_usec * 1e-6 + r.ru_stime.tv_sec + r.ru_stime.tv_usec * 1e-6;
    return (double)std::clock() / CLOCKS_PER_SEC;
#endif
}

}  // namespace rt
