use crate::language::Language;

pub type Words = [&'static str; Language::ALL.len()];

pub fn pick(language: Language, words: Words) -> &'static str {
    words[language as usize]
}

pub const ABOUT: Words = [
    "Trình cài đặt app nghe nhạc offline cho Windows",
    "Installer for an offline music player on Windows",
    "Windows 离线音乐播放器安装程序",
    "Windows용 오프라인 음악 플레이어 설치 프로그램",
    "Windows 用オフライン音楽プレーヤーのインストーラー",
    "ตัวติดตั้งโปรแกรมเล่นเพลงออฟไลน์สำหรับ Windows",
];
pub const UNINSTALL_TITLE: Words = [
    "Gỡ cài đặt Puw Player khỏi máy tính này",
    "Uninstall Puw Player from this computer",
    "从此电脑卸载 Puw Player",
    "이 컴퓨터에서 Puw Player 제거",
    "このパソコンから Puw Player をアンインストール",
    "ถอนการติดตั้ง Puw Player ออกจากคอมพิวเตอร์นี้",
];
pub const INSTALL_DIR: Words = [
    "Thư mục cài đặt",
    "Installation folder",
    "安装文件夹",
    "설치 폴더",
    "インストール先フォルダー",
    "โฟลเดอร์ติดตั้ง",
];
pub const FOLDER: Words = [
    "Thư mục",
    "Folder",
    "文件夹",
    "폴더",
    "フォルダー",
    "โฟลเดอร์",
];
pub const BROWSE: Words = [
    "Chọn thư mục…",
    "Browse…",
    "浏览…",
    "찾아보기…",
    "参照…",
    "เลือกโฟลเดอร์…",
];
pub const PICK_DIR: Words = [
    "Chọn thư mục cài đặt Puw Player",
    "Choose Puw Player installation folder",
    "选择 Puw Player 安装文件夹",
    "Puw Player 설치 폴더 선택",
    "Puw Player のインストール先フォルダーを選択",
    "เลือกโฟลเดอร์ติดตั้ง Puw Player",
];
pub const START_MENU: Words = [
    "Tạo lối tắt trong Start Menu",
    "Create Start Menu shortcut",
    "创建开始菜单快捷方式",
    "시작 메뉴에 바로 가기 만들기",
    "スタートメニューにショートカットを作成",
    "สร้างทางลัดในเมนูเริ่ม",
];
pub const DESKTOP: Words = [
    "Tạo lối tắt ngoài Desktop",
    "Create Desktop shortcut",
    "创建桌面快捷方式",
    "바탕 화면에 바로 가기 만들기",
    "デスクトップにショートカットを作成",
    "สร้างทางลัดบนเดสก์ท็อป",
];
pub const LAUNCH: Words = [
    "Mở Puw Player sau khi cài xong",
    "Launch Puw Player after installation",
    "安装完成后打开 Puw Player",
    "설치 후 Puw Player 실행",
    "インストール後に Puw Player を起動",
    "เปิด Puw Player หลังติดตั้งเสร็จ",
];
pub const CHANGES: Words = [
    "Quyền & thay đổi trên máy",
    "Permissions & system changes",
    "权限与系统更改",
    "권한 및 시스템 변경 사항",
    "権限とシステムへの変更",
    "สิทธิ์และการเปลี่ยนแปลงในเครื่อง",
];
pub const UAC_GRANTED: Words = [
    "• Quyền quản trị (UAC): Đã cấp",
    "• Administrator (UAC): Granted",
    "• 管理员权限 (UAC)：已授予",
    "• 관리자 권한(UAC): 허용됨",
    "• 管理者権限 (UAC): 許可済み",
    "• สิทธิ์ผู้ดูแล (UAC): ได้รับแล้ว",
];
pub const UAC_ASKS: Words = [
    "• Quyền quản trị (UAC): Sẽ hỏi khi bấm để ghi vào thư mục hệ thống",
    "• Administrator (UAC): Will prompt to write the system folder",
    "• 管理员权限 (UAC)：写入系统文件夹时会询问",
    "• 관리자 권한(UAC): 시스템 폴더에 쓸 때 확인합니다",
    "• 管理者権限 (UAC): システムフォルダーに書き込むときに確認します",
    "• สิทธิ์ผู้ดูแล (UAC): จะถามเมื่อต้องเขียนลงโฟลเดอร์ระบบ",
];
pub const UAC_NOT_NEEDED: Words = [
    "• Quyền quản trị (UAC): Không cần (cài trong thư mục người dùng)",
    "• Administrator (UAC): Not required (user folder install)",
    "• 管理员权限 (UAC)：不需要（安装在用户文件夹）",
    "• 관리자 권한(UAC): 필요 없음(사용자 폴더에 설치)",
    "• 管理者権限 (UAC): 不要 (ユーザーフォルダーにインストール)",
    "• สิทธิ์ผู้ดูแล (UAC): ไม่ต้องใช้ (ติดตั้งในโฟลเดอร์ผู้ใช้)",
];
pub const REGISTERS: Words = [
    "• Đăng ký gỡ cài đặt trong Windows Settings -> Apps",
    "• Registers uninstall entry in Windows Settings -> Apps",
    "• 在 Windows 设置 -> 应用中登记卸载项",
    "• Windows 설정 -> 앱에 제거 항목을 등록합니다",
    "• Windows の設定 -> アプリにアンインストール項目を登録します",
    "• ลงทะเบียนรายการถอนการติดตั้งใน Windows Settings -> Apps",
];
pub const REMOVES: Words = [
    "• Đóng Puw Player, xoá lối tắt và mục Settings -> Apps",
    "• Closes Puw Player, removes shortcuts and the Settings -> Apps entry",
    "• 关闭 Puw Player，删除快捷方式和设置 -> 应用中的条目",
    "• Puw Player를 종료하고 바로 가기와 설정 -> 앱 항목을 삭제합니다",
    "• Puw Player を終了し、ショートカットとアプリ一覧の項目を削除します",
    "• ปิด Puw Player ลบทางลัดและรายการใน Settings -> Apps",
];
pub const KEEPS: Words = [
    "• Giữ nguyên thư viện và cài đặt tại %APPDATA%\\puw-player",
    "• Keeps your library and settings in %APPDATA%\\puw-player",
    "• 保留 %APPDATA%\\puw-player 中的音乐库和设置",
    "• %APPDATA%\\puw-player의 보관함과 설정은 그대로 둡니다",
    "• %APPDATA%\\puw-player のライブラリと設定は残します",
    "• เก็บคลังเพลงและการตั้งค่าไว้ที่ %APPDATA%\\puw-player",
];
pub const UNSIGNED: Words = [
    "Bản cài đặt chưa có chữ ký số (Unsigned) · Chỉ tải từ github.com/erikpuw/puw-player",
    "Unsigned installer build · Download only from github.com/erikpuw/puw-player",
    "安装程序未经数字签名 · 请仅从 github.com/erikpuw/puw-player 下载",
    "디지털 서명이 없는 설치 파일 · github.com/erikpuw/puw-player에서만 받으세요",
    "デジタル署名のないインストーラー · 入手は github.com/erikpuw/puw-player からのみ",
    "ตัวติดตั้งไม่มีลายเซ็นดิจิทัล · ดาวน์โหลดจาก github.com/erikpuw/puw-player เท่านั้น",
];
pub const INSTALL: Words = ["Cài đặt", "Install", "安装", "설치", "インストール", "ติดตั้ง"];
pub const UNINSTALL: Words = [
    "Gỡ cài đặt",
    "Uninstall",
    "卸载",
    "제거",
    "アンインストール",
    "ถอนการติดตั้ง",
];
pub const CLOSE: Words = ["Đóng", "Cancel", "取消", "취소", "キャンセル", "ยกเลิก"];
pub const FINISH: Words = ["Hoàn tất", "Finish", "完成", "마침", "完了", "เสร็จสิ้น"];
pub const INSTALLING: Words = [
    "Đang cài đặt…",
    "Installing…",
    "正在安装…",
    "설치 중…",
    "インストール中…",
    "กำลังติดตั้ง…",
];
pub const UNINSTALLING: Words = [
    "Đang gỡ…",
    "Uninstalling…",
    "正在卸载…",
    "제거 중…",
    "アンインストール中…",
    "กำลังถอน…",
];
pub const INSTALL_WAIT: Words = [
    "Đang cài đặt Puw Player, vui lòng chờ…",
    "Installing Puw Player, please wait…",
    "正在安装 Puw Player，请稍候…",
    "Puw Player를 설치하고 있습니다. 잠시 기다려 주세요…",
    "Puw Player をインストールしています。お待ちください…",
    "กำลังติดตั้ง Puw Player โปรดรอสักครู่…",
];
pub const UNINSTALL_WAIT: Words = [
    "Đang gỡ cài đặt Puw Player, vui lòng chờ…",
    "Uninstalling Puw Player, please wait…",
    "正在卸载 Puw Player，请稍候…",
    "Puw Player를 제거하고 있습니다. 잠시 기다려 주세요…",
    "Puw Player をアンインストールしています。お待ちください…",
    "กำลังถอนการติดตั้ง Puw Player โปรดรอสักครู่…",
];
pub const INSTALLED: Words = [
    "Đã cài đặt thành công {app} tại {}",
    "{app} installed to {}",
    "{app} 已安装到 {}",
    "{app} 설치 완료: {}",
    "{app} を {} にインストールしました",
    "ติดตั้ง {app} ที่ {} แล้ว",
];
pub const UNINSTALLED: Words = [
    "Đã gỡ cài đặt Puw Player khỏi máy.",
    "Puw Player has been uninstalled.",
    "Puw Player 已卸载。",
    "Puw Player를 제거했습니다.",
    "Puw Player をアンインストールしました。",
    "ถอนการติดตั้ง Puw Player แล้ว",
];
pub const UAC_REFUSED: Words = [
    "Đã huỷ xin quyền quản trị (UAC): {}",
    "UAC elevation cancelled: {}",
    "已取消管理员权限请求 (UAC)：{}",
    "관리자 권한 요청이 취소되었습니다(UAC): {}",
    "管理者権限の要求がキャンセルされました (UAC): {}",
    "ยกเลิกการขอสิทธิ์ผู้ดูแล (UAC): {}",
];
