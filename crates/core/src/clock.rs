//! Local clock preferences shared by both interfaces.
use chrono::{DateTime, Datelike, TimeZone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockFormat {
    TwelveHour,
    TwentyFourHour,
}

pub fn format_deadline<Tz: TimeZone>(
    at: &DateTime<Tz>,
    now: &DateTime<Tz>,
    format: ClockFormat,
) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let time = at.format(match format {
        ClockFormat::TwelveHour => "%-I:%M %p",
        ClockFormat::TwentyFourHour => "%H:%M",
    });
    if now.date_naive().succ_opt() == Some(at.date_naive()) {
        format!("{time} tomorrow")
    } else if at.date_naive() == now.date_naive() {
        time.to_string()
    } else {
        let date = at.format(if at.year() == now.year() {
            "%b %-d"
        } else {
            "%b %-d, %Y"
        });
        format!("{time} on {date}")
    }
}

/// Read the user's clock setting without changing the process locale.
pub fn clock_format() -> ClockFormat {
    if prefers_twelve_hour() {
        ClockFormat::TwelveHour
    } else {
        ClockFormat::TwentyFourHour
    }
}

#[cfg(target_os = "macos")]
fn prefers_twelve_hour() -> bool {
    use std::{
        ffi::{c_char, c_void},
        ptr,
    };
    type Ref = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(allocator: Ref, bytes: *const c_char, encoding: u32) -> Ref;
        fn CFLocaleCopyCurrent() -> Ref;
        fn CFDateFormatterCreateDateFormatFromTemplate(
            allocator: Ref,
            template: Ref,
            options: u64,
            locale: Ref,
        ) -> Ref;
        fn CFStringGetCString(string: Ref, buffer: *mut c_char, size: isize, encoding: u32)
        -> bool;
        fn CFRelease(value: Ref);
    }
    // Every Create/Copy reference is released here; CF never retains the stack buffer.
    unsafe {
        let template = CFStringCreateWithCString(ptr::null(), c"j".as_ptr(), 0x08000100);
        let locale = CFLocaleCopyCurrent();
        let format = CFDateFormatterCreateDateFormatFromTemplate(ptr::null(), template, 0, locale);
        let mut buffer = [0_i8; 128];
        let valid = !format.is_null()
            && CFStringGetCString(
                format,
                buffer.as_mut_ptr(),
                buffer.len() as isize,
                0x08000100,
            );
        for value in [format, locale, template] {
            if !value.is_null() {
                CFRelease(value);
            }
        }
        valid && buffer.contains(&(b'a' as i8))
    }
}

#[cfg(target_os = "windows")]
fn prefers_twelve_hour() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocaleInfoEx(locale: *const u16, kind: u32, data: *mut u16, count: i32) -> i32;
    }
    let mut value = [0_u16; 8];
    // Null selects the user's default locale. LOCALE_ITIME is 0 for a 12-hour clock.
    unsafe {
        GetLocaleInfoEx(std::ptr::null(), 0x23, value.as_mut_ptr(), 8) > 0
            && value[0] == b'0' as u16
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn prefers_twelve_hour() -> bool {
    // locale honors LC_ALL, LC_TIME and LANG, including installed locale definitions.
    std::process::Command::new("locale")
        .args(["-k", "LC_TIME"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .is_some_and(|output| {
            String::from_utf8_lossy(&output.stdout).lines().any(|line| {
                line.strip_prefix("t_fmt=").is_some_and(|format| {
                    format.contains("%r") || format.contains("%I") || format.contains("%l")
                })
            })
        })
}
