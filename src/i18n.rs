use serde::{Deserialize, Serialize};

/// Supported languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Vi,
    En,
    Ru,
    Zh,
}

impl Language {
    pub const ALL: [Language; 4] = [Language::Vi, Language::En, Language::Ru, Language::Zh];

    pub fn label(self) -> &'static str {
        match self {
            Language::Vi => "VN",
            Language::En => "EN",
            Language::Ru => "RU",
            Language::Zh => "CN",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "en" => Language::En,
            "ru" => Language::Ru,
            "zh" => Language::Zh,
            _ => Language::Vi,
        }
    }

    pub fn to_key(self) -> &'static str {
        match self {
            Language::Vi => "vi",
            Language::En => "en",
            Language::Ru => "ru",
            Language::Zh => "zh",
        }
    }
}

/// All translatable UI strings.
pub struct Tr {
    pub controls: &'static str,
    pub start: &'static str,
    pub stop: &'static str,
    pub data: &'static str,
    pub proxy: &'static str,
    pub result_folder: &'static str,
    pub configuration: &'static str,
    pub threads: &'static str,
    pub api_version: &'static str,
    pub loaded_data: &'static str,
    pub proxies: &'static str,
    pub accounts: &'static str,
    pub statistics: &'static str,
    pub live: &'static str,
    pub die: &'static str,
    pub retries: &'static str,
    pub unknown: &'static str,
    pub progress: &'static str,
    pub checked: &'static str,
    pub remaining: &'static str,
    pub elapsed: &'static str,
    pub speed_label: &'static str,
    pub running: &'static str,
    pub idle: &'static str,
    // About section
    pub contact_us: &'static str,
    pub buy_ig: &'static str,
    pub trusted_partners: &'static str,
    pub data_format: &'static str,
}

pub fn get(lang: Language) -> Tr {
    match lang {
        Language::Vi => TR_VI,
        Language::En => TR_EN,
        Language::Ru => TR_RU,
        Language::Zh => TR_ZH,
    }
}

const TR_VI: Tr = Tr {
    controls: "ĐIỀU KHIỂN",
    start: "BẮT ĐẦU",
    stop: "DỪNG",
    data: "DỮ LIỆU",
    proxy: "PROXY",
    result_folder: "THƯ MỤC KẾT QUẢ",
    configuration: "CẤU HÌNH",
    threads: "Luồng",
    api_version: "Phiên bản API",
    loaded_data: "DỮ LIỆU ĐÃ TẢI",
    proxies: "PROXY",
    accounts: "TÀI KHOẢN",
    statistics: "THỐNG KÊ",
    live: "SỐNG",
    die: "CHẾT",
    retries: "THỬ LẠI",
    unknown: "KHÔNG RÕ",
    progress: "TIẾN ĐỘ",
    checked: "đã kiểm tra",
    remaining: "còn lại",
    elapsed: "Thời gian",
    speed_label: "tốc độ",
    running: "ĐANG CHẠY",
    idle: "CHỜ",
    contact_us: "LIÊN HỆ VỚI CHÚNG TÔI",
    buy_ig: "Mua tài khoản IG giá tốt",
    trusted_partners: "ĐỐI TÁC TIN CẬY",
    data_format: "Định dạng dữ liệu",
};

const TR_EN: Tr = Tr {
    controls: "CONTROLS",
    start: "START",
    stop: "STOP",
    data: "DATA",
    proxy: "PROXY",
    result_folder: "RESULT FOLDER",
    configuration: "CONFIGURATION",
    threads: "Threads",
    api_version: "API Version",
    loaded_data: "LOADED DATA",
    proxies: "PROXIES",
    accounts: "ACCOUNTS",
    statistics: "STATISTICS",
    live: "LIVE",
    die: "DIE",
    retries: "RETRIES",
    unknown: "UNKNOWN",
    progress: "PROGRESS",
    checked: "checked",
    remaining: "remaining",
    elapsed: "Elapsed",
    speed_label: "speed",
    running: "RUNNING",
    idle: "IDLE",
    contact_us: "CONTACT US",
    buy_ig: "Buy quality IG accounts",
    trusted_partners: "TRUSTED PARTNERS",
    data_format: "Data Format",
};

const TR_RU: Tr = Tr {
    controls: "УПРАВЛЕНИЕ",
    start: "СТАРТ",
    stop: "СТОП",
    data: "ДАННЫЕ",
    proxy: "ПРОКСИ",
    result_folder: "ПАПКА РЕЗУЛЬТАТОВ",
    configuration: "НАСТРОЙКИ",
    threads: "Потоки",
    api_version: "Версия API",
    loaded_data: "ЗАГРУЖЕННЫЕ ДАННЫЕ",
    proxies: "ПРОКСИ",
    accounts: "АККАУНТЫ",
    statistics: "СТАТИСТИКА",
    live: "ЖИВОЙ",
    die: "МЁРТВ",
    retries: "ПОВТОР",
    unknown: "НЕИЗВ.",
    progress: "ПРОГРЕСС",
    checked: "проверено",
    remaining: "осталось",
    elapsed: "Время",
    speed_label: "скорость",
    running: "РАБОТАЕТ",
    idle: "ОЖИДАНИЕ",
    contact_us: "СВЯЗАТЬСЯ С НАМИ",
    buy_ig: "Купить аккаунты IG",
    trusted_partners: "НАДЁЖНЫЕ ПАРТНЁРЫ",
    data_format: "Формат данных",
};

const TR_ZH: Tr = Tr {
    controls: "控制",
    start: "开始",
    stop: "停止",
    data: "数据",
    proxy: "代理",
    result_folder: "结果文件夹",
    configuration: "配置",
    threads: "线程",
    api_version: "API 版本",
    loaded_data: "已加载数据",
    proxies: "代理",
    accounts: "账号",
    statistics: "统计",
    live: "存活",
    die: "失效",
    retries: "重试",
    unknown: "未知",
    progress: "进度",
    checked: "已检查",
    remaining: "剩余",
    elapsed: "耗时",
    speed_label: "速度",
    running: "运行中",
    idle: "空闲",
    contact_us: "联系我们",
    buy_ig: "购买优质IG账号",
    trusted_partners: "可信赖的合作伙伴",
    data_format: "数据格式",
};
