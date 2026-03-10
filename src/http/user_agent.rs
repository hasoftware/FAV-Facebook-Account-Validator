/// Constant User-Agent strings used for Instagram API requests.

/// Samsung Galaxy S7 Android User-Agent (used by IGAndroidApi).
pub const SAMSUNG_ANDROID_UA: &str = 
    "Instagram 361.0.0.0.84 Android (28/9; 480dpi; 1080x1920; samsung; SM-G930F; herolte; samsungexynos8890; en_US; 673256705)";

/// Chrome 129 on Windows 10 (used by IGWebApi).
pub const CHROME129_WINDOWS_UA: &str = 
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Safari/537.36";

/// Build the desktop browser headers for Web API requests.
/// Maps to C# `IGWebApi.DesktopBrowserUGHeader` + `PostHeaderBuilder`.
pub fn web_api_headers() -> Vec<(&'static str, &'static str)> {
    vec![
        ("accept", "*/*"),
        ("accept-language", "en-US,en;q=0.9"),
        ("priority", "u=1, i"),
        ("sec-fetch-dest", "empty"),
        ("sec-fetch-mode", "cors"),
        ("sec-fetch-site", "same-origin"),
        ("sec-ch-ua", "\"Google Chrome\";v=\"129\", \"Not=A?Brand\";v=\"8\", \"Chromium\";v=\"129\""),
        ("sec-ch-ua-mobile", "?0"),
        ("sec-ch-ua-platform", "\"Windows\""),
        ("sec-ch-ua-model", "\"\""),
        ("sec-ch-ua-platform-version", "\"15.0.0\""),
        ("user-agent", CHROME129_WINDOWS_UA),
        ("x-fb-friendly-name", "PolarisProfilePageContentQuery"),
        ("x-ig-app-id", "936619743392459"),
    ]
}
