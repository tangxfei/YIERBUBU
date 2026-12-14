//! 机械键盘 clack 声效（仅 Windows）。
//!
//! 音频为程序合成的原创 wav（噪声爆 + 共振峰，见 tools/clack_daemon.py 的
//! 合成参数），通过 `include_bytes!` 内嵌进二进制，零版权风险、零外部文件依赖。
//!
//! 播放走 `winmm!PlaySoundW` 的 `SND_ASYNC | SND_MEMORY`：异步、不阻塞
//! pet-input 工作线程，且直接读内嵌内存（数据为 `&'static [u8]`，播放期间恒有效）。
//! 这里用 `#[link]` 直接声明 FFI，而非给 `windows` crate 增加 `Win32_Media_Audio`
//! feature，以免绑定到特定 crate 版本的 API 签名。

use core::ffi::c_void;
use core::ptr::null_mut;

const SND_ASYNC: u32 = 0x0001;
const SND_NODEFAULT: u32 = 0x0002;
const SND_MEMORY: u32 = 0x0004;

#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(psz_sound: *const u16, hmod: *mut c_void, fdw_sound: u32) -> i32;
}

// 相对本文件（src-tauri/src/pet_input/）上两级到 src-tauri/，再进 assets/。
static KEY_DOWN: &[u8] = include_bytes!("../../assets/clack_down.wav");
static CLICK: &[u8] = include_bytes!("../../assets/click.wav");

fn play(data: &'static [u8]) {
    // SND_ASYNC 下新调用会打断上一次播放；按键声短促（<=60ms），听感为连续哒哒声。
    let _ = unsafe {
        PlaySoundW(
            data.as_ptr() as *const u16,
            null_mut(),
            SND_ASYNC | SND_MEMORY | SND_NODEFAULT,
        )
    };
}

/// 键按下：clack（60ms，2100Hz 共振）。
pub fn key_down() {
    play(KEY_DOWN);
}

/// 鼠标左/右键按下：soft click（25ms，1500Hz 共振）。
pub fn click() {
    play(CLICK);
}
