use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Vietnamese,
    English,
    Chinese,
    Korean,
    Japanese,
    Thai,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::Vietnamese,
        Language::English,
        Language::Chinese,
        Language::Korean,
        Language::Japanese,
        Language::Thai,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::Vietnamese => "vi",
            Language::English => "en",
            Language::Chinese => "zh",
            Language::Korean => "ko",
            Language::Japanese => "ja",
            Language::Thai => "th",
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
            .unwrap_or_default()
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::Vietnamese => "Tiếng Việt",
            Language::English => "English",
            Language::Chinese => "简体中文",
            Language::Korean => "한국어",
            Language::Japanese => "日本語",
            Language::Thai => "ไทย",
        }
    }

    pub fn font_family(self) -> &'static str {
        match self {
            Language::Vietnamese | Language::English => "Segoe UI",
            Language::Chinese => "Microsoft YaHei UI",
            Language::Korean => "Malgun Gothic",
            Language::Japanese => "Yu Gothic UI",
            Language::Thai => "Leelawadee UI",
        }
    }
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set_language(language: Language) {
    CURRENT.store(language as usize, Ordering::Relaxed);
}

pub fn language() -> Language {
    Language::ALL[CURRENT.load(Ordering::Relaxed)]
}

pub fn tr<'a>(vi: &'a str, en: &'a str) -> &'a str {
    translate(language(), vi, en)
}

pub fn translate<'a>(language: Language, vi: &'a str, en: &'a str) -> &'a str {
    let column = match language {
        Language::Vietnamese => return vi,
        Language::English => return en,
        Language::Chinese => 0,
        Language::Korean => 1,
        Language::Japanese => 2,
        Language::Thai => 3,
    };
    TRANSLATIONS
        .iter()
        .find(|(key, _)| *key == en)
        .map_or(en, |(_, texts)| texts[column])
}

#[rustfmt::skip]
static TRANSLATIONS: &[(&str, [&str; 4])] = &[
    ("Track progress", ["播放进度", "재생 위치", "再生位置", "ตำแหน่งการเล่น"]),
    ("Volume", ["音量", "음량", "音量", "ระดับเสียง"]),
    ("Search songs", ["搜索歌曲", "곡 검색", "曲を検索", "ค้นหาเพลง"]),
    ("Search songs…", ["搜索歌曲…", "곡 검색…", "曲を検索…", "ค้นหาเพลง…"]),
    ("Clear search", ["清除搜索", "검색어 지우기", "検索をクリア", "ล้างการค้นหา"]),
    ("File not found", ["找不到文件", "파일을 찾을 수 없음", "ファイルが見つかりません", "ไม่พบไฟล์"]),
    ("No track selected", ["未选择歌曲", "선택한 곡 없음", "曲が選択されていません", "ยังไม่ได้เลือกเพลง"]),
    ("Pick a song to start", ["选择一首歌曲开始播放", "재생할 곡을 선택하세요", "再生する曲を選んでください", "เลือกเพลงเพื่อเริ่มเล่น"]),
    ("Remove from library?", ["从音乐库中移除？", "보관함에서 제거할까요?", "ライブラリから削除しますか？", "นำออกจากคลังเพลงหรือไม่"]),
    ("Add music", ["添加音乐", "음악 추가", "音楽を追加", "เพิ่มเพลง"]),
    ("Lyrics", ["歌词", "가사", "歌詞", "เนื้อเพลง"]),
    ("Settings", ["设置", "설정", "設定", "การตั้งค่า"]),
    ("Minimize", ["最小化", "최소화", "最小化", "ย่อหน้าต่าง"]),
    ("Restore", ["还原", "이전 크기로 복원", "元に戻す", "คืนค่าขนาด"]),
    ("Maximize", ["最大化", "최대화", "最大化", "ขยายหน้าต่าง"]),
    ("Close", ["关闭", "닫기", "閉じる", "ปิด"]),
    ("Add music files…", ["添加音乐文件…", "음악 파일 추가…", "音楽ファイルを追加…", "เพิ่มไฟล์เพลง…"]),
    ("Add folder…", ["添加文件夹…", "폴더 추가…", "フォルダーを追加…", "เพิ่มโฟลเดอร์…"]),
    ("No artwork", ["无封面", "앨범 아트 없음", "アートワークなし", "ไม่มีภาพปก"]),
    (", best on headphones", ["，建议使用耳机聆听", ", 헤드폰 권장", "、ヘッドホン推奨", " เหมาะกับการฟังด้วยหูฟัง"]),
    ("Shuffle", ["随机播放", "셔플", "シャッフル", "สุ่มเพลง"]),
    ("Back 10 seconds", ["后退 10 秒", "10초 뒤로", "10 秒戻る", "ย้อนกลับ 10 วินาที"]),
    ("Previous", ["上一首", "이전 곡", "前の曲", "เพลงก่อนหน้า"]),
    ("Pause", ["暂停", "일시정지", "一時停止", "หยุดชั่วคราว"]),
    ("Play", ["播放", "재생", "再生", "เล่น"]),
    ("Next", ["下一首", "다음 곡", "次の曲", "เพลงถัดไป"]),
    ("Forward 10 seconds", ["前进 10 秒", "10초 앞으로", "10 秒進む", "ข้ามไป 10 วินาที"]),
    ("Repeat: off", ["循环：关闭", "반복: 끔", "リピート: オフ", "เล่นซ้ำ: ปิด"]),
    ("Repeat: all", ["循环：全部", "반복: 전체", "リピート: 全曲", "เล่นซ้ำ: ทั้งหมด"]),
    ("Repeat: one track", ["循环：单曲", "반복: 한 곡", "リピート: 1 曲", "เล่นซ้ำ: เพลงเดียว"]),
    ("Stop", ["停止", "정지", "停止", "หยุด"]),
    ("Songs", ["歌曲", "곡", "曲", "เพลง"]),
    ("New playlist", ["新建播放列表", "새 재생목록", "新しいプレイリスト", "เพลย์ลิสต์ใหม่"]),
    ("Remove from library", ["从音乐库中移除", "보관함에서 제거", "ライブラリから削除", "นำออกจากคลังเพลง"]),
    ("Add to playlist", ["添加到播放列表", "재생목록에 추가", "プレイリストに追加", "เพิ่มลงในเพลย์ลิสต์"]),
    ("No matching songs.", ["没有匹配的歌曲。", "일치하는 곡이 없습니다.", "一致する曲がありません。", "ไม่พบเพลงที่ตรงกัน"]),
    ("No songs yet. Add files or a folder with the + button at the top.", ["还没有歌曲。点击右上角的 + 按钮添加文件或文件夹。", "아직 곡이 없습니다. 위쪽의 + 버튼으로 파일이나 폴더를 추가하세요.", "まだ曲がありません。上の + ボタンからファイルやフォルダーを追加してください。", "ยังไม่มีเพลง เพิ่มไฟล์หรือโฟลเดอร์ด้วยปุ่ม + ด้านบน"]),
    ("Play playlist", ["播放此列表", "재생목록 재생", "プレイリストを再生", "เล่นเพลย์ลิสต์"]),
    ("Rename playlist", ["重命名播放列表", "재생목록 이름 변경", "プレイリスト名を変更", "เปลี่ยนชื่อเพลย์ลิสต์"]),
    ("Delete playlist", ["删除播放列表", "재생목록 삭제", "プレイリストを削除", "ลบเพลย์ลิสต์"]),
    ("Delete this playlist?", ["删除此播放列表？", "이 재생목록을 삭제할까요?", "このプレイリストを削除しますか？", "ลบเพลย์ลิสต์นี้หรือไม่"]),
    ("Remove from playlist", ["从播放列表中移除", "재생목록에서 제거", "プレイリストから削除", "นำออกจากเพลย์ลิสต์"]),
    ("This playlist is empty.", ["此播放列表为空。", "재생목록이 비어 있습니다.", "このプレイリストは空です。", "เพลย์ลิสต์นี้ว่างเปล่า"]),
    ("Pick a playlist on the left.", ["请在左侧选择一个播放列表。", "왼쪽에서 재생목록을 선택하세요.", "左からプレイリストを選んでください。", "เลือกเพลย์ลิสต์ทางด้านซ้าย"]),
    ("Shift lyrics 0.5 s later", ["歌词延后 0.5 秒", "가사 0.5초 늦추기", "歌詞を 0.5 秒遅らせる", "เลื่อนเนื้อเพลงให้ช้าลง 0.5 วินาที"]),
    ("Shift lyrics 0.5 s earlier", ["歌词提前 0.5 秒", "가사 0.5초 앞당기기", "歌詞を 0.5 秒早める", "เลื่อนเนื้อเพลงให้เร็วขึ้น 0.5 วินาที"]),
    ("Follow song", ["跟随歌曲", "곡 따라가기", "曲に追従", "เลื่อนตามเพลง"]),
    ("Close settings", ["关闭设置", "설정 닫기", "設定を閉じる", "ปิดการตั้งค่า"]),
    ("Appearance", ["外观", "화면 모드", "外観", "ธีม"]),
    ("System", ["跟随系统", "시스템", "システム", "ตามระบบ"]),
    ("Light", ["浅色", "라이트", "ライト", "สว่าง"]),
    ("Dark", ["深色", "다크", "ダーク", "มืด"]),
    ("Language", ["语言", "언어", "言語", "ภาษา"]),
    ("Fetch lyrics from LRCLIB", ["从 LRCLIB 获取歌词", "LRCLIB에서 가사 가져오기", "LRCLIB から歌詞を取得", "ดึงเนื้อเพลงจาก LRCLIB"]),
    ("Only title, artist, album and duration are sent.", ["仅发送歌名、歌手、专辑和时长。", "제목, 아티스트, 앨범, 길이만 전송됩니다.", "曲名、アーティスト、アルバム、長さのみ送信します。", "ส่งเฉพาะชื่อเพลง ศิลปิน อัลบั้ม และความยาว"]),
    ("Clean up broken songs", ["清理失效歌曲", "재생할 수 없는 곡 정리", "無効な曲を整理", "ล้างเพลงที่เสีย"]),
    ("Removes songs whose file is no longer on disk.", ["移除文件已不在电脑上的歌曲。", "파일이 없어진 곡을 보관함에서 제거합니다.", "ファイルが見つからない曲を削除します。", "นำเพลงที่ไม่มีไฟล์ในเครื่องแล้วออก"]),
    ("Clean up", ["清理", "정리", "整理", "ล้าง"]),
    ("Downloaded lyrics are saved in the library and work offline.", ["下载的歌词会保存在音乐库中，离线时也能使用。", "내려받은 가사는 보관함에 저장되어 오프라인에서도 볼 수 있습니다.", "取得した歌詞はライブラリに保存され、オフラインでも使えます。", "เนื้อเพลงที่ดาวน์โหลดจะเก็บไว้ในคลังเพลงและใช้แบบออฟไลน์ได้"]),
    ("Reading library…", ["正在读取音乐库…", "보관함을 읽는 중…", "ライブラリを読み込み中…", "กำลังอ่านคลังเพลง…"]),
    ("Dismiss", ["关闭通知", "알림 닫기", "通知を閉じる", "ปิดการแจ้งเตือน"]),
    ("No playlists yet.", ["还没有播放列表。", "아직 재생목록이 없습니다.", "まだプレイリストがありません。", "ยังไม่มีเพลย์ลิสต์"]),
    ("Create new playlist", ["新建播放列表", "새 재생목록 만들기", "新しいプレイリストを作成", "สร้างเพลย์ลิสต์ใหม่"]),
    ("New playlist…", ["新建播放列表…", "새 재생목록…", "新しいプレイリスト…", "เพลย์ลิสต์ใหม่…"]),
    ("The song is removed from the library and playlists. The music file on disk is not deleted.", ["歌曲将从音乐库和播放列表中移除，电脑上的音乐文件不会被删除。", "곡이 보관함과 재생목록에서 제거됩니다. PC에 있는 음악 파일은 삭제되지 않습니다.", "曲はライブラリとプレイリストから削除されます。パソコン上の音楽ファイルは削除されません。", "เพลงจะถูกนำออกจากคลังเพลงและเพลย์ลิสต์ ไฟล์เพลงในเครื่องจะไม่ถูกลบ"]),
    ("The playlist will be removed from the library. Music files on disk are not affected.", ["播放列表将从音乐库中删除，电脑上的音乐文件不受影响。", "재생목록이 보관함에서 삭제됩니다. PC에 있는 음악 파일은 그대로 유지됩니다.", "プレイリストはライブラリから削除されます。パソコン上の音楽ファイルには影響しません。", "เพลย์ลิสต์จะถูกลบออกจากคลังเพลง ไฟล์เพลงในเครื่องจะไม่ได้รับผลกระทบ"]),
    ("Cancel", ["取消", "취소", "キャンセル", "ยกเลิก"]),
    ("Delete", ["删除", "삭제", "削除", "ลบ"]),
    ("Save", ["保存", "저장", "保存", "บันทึก"]),
    ("Playlist name cannot be empty", ["播放列表名称不能为空", "재생목록 이름을 입력하세요", "プレイリスト名を入力してください", "ชื่อเพลย์ลิสต์ต้องไม่ว่างเปล่า"]),
    ("No cached lyrics (offline mode)", ["没有已保存的歌词（离线模式）", "저장된 가사가 없습니다(오프라인 모드)", "保存済みの歌詞がありません（オフラインモード）", "ไม่มีเนื้อเพลงที่บันทึกไว้ (โหมดออฟไลน์)"]),
    ("LRCLIB has no lyrics for this track", ["LRCLIB 没有这首歌的歌词", "LRCLIB에 이 곡의 가사가 없습니다", "LRCLIB にこの曲の歌詞はありません", "LRCLIB ไม่มีเนื้อเพลงของเพลงนี้"]),
    ("LRCLIB is busy right now ({status}). Try again in a few minutes.", ["LRCLIB 目前繁忙（{status}）。请几分钟后再试。", "LRCLIB 서버가 혼잡합니다({status}). 몇 분 뒤에 다시 시도하세요.", "LRCLIB が混み合っています（{status}）。数分後にもう一度お試しください。", "ขณะนี้ LRCLIB ไม่ว่าง ({status}) ลองใหม่ในอีกไม่กี่นาที"]),
    ("No lyrics found for this track", ["未找到这首歌的歌词", "이 곡의 가사를 찾을 수 없습니다", "この曲の歌詞が見つかりません", "ไม่พบเนื้อเพลงของเพลงนี้"]),
    ("Lyrics download timed out", ["歌词下载超时", "가사 다운로드 시간이 초과되었습니다", "歌詞の取得がタイムアウトしました", "หมดเวลาดาวน์โหลดเนื้อเพลง"]),
    ("Network error while fetching lyrics:", ["获取歌词时出现网络错误：", "가사를 가져오는 중 네트워크 오류:", "歌詞の取得中にネットワークエラー:", "เครือข่ายขัดข้องขณะดึงเนื้อเพลง:"]),
    ("Could not read the lyrics response:", ["无法读取返回的歌词：", "가사 응답을 읽을 수 없습니다:", "歌詞の応答を読み取れません:", "อ่านข้อมูลเนื้อเพลงที่ได้รับไม่ได้:"]),
    ("a few", ["几", "몇", "数", "ไม่กี่"]),
    ("LRCLIB rate limit reached, try again in {retry} seconds", ["LRCLIB 请求过于频繁，请在 {retry} 秒后重试", "LRCLIB 요청 한도에 도달했습니다. {retry}초 뒤에 다시 시도하세요", "LRCLIB のリクエスト制限に達しました。{retry} 秒後にもう一度お試しください", "ส่งคำขอถึง LRCLIB เกินขีดจำกัด ลองใหม่ในอีก {retry} วินาที"]),
    ("LRCLIB returned error", ["LRCLIB 返回错误", "LRCLIB 오류", "LRCLIB がエラーを返しました", "LRCLIB ส่งข้อผิดพลาดกลับมา"]),
    ("Could not open the library: {error}. Using temporary memory.", ["无法打开音乐库：{error}。正在使用临时内存。", "보관함을 열 수 없습니다: {error}. 임시 메모리를 사용합니다.", "ライブラリを開けません: {error}。一時メモリを使用します。", "เปิดคลังเพลงไม่ได้: {error} กำลังใช้หน่วยความจำชั่วคราว"]),
    ("This playlist has no tracks yet.", ["此播放列表还没有歌曲。", "이 재생목록에는 아직 곡이 없습니다.", "このプレイリストにはまだ曲がありません。", "เพลย์ลิสต์นี้ยังไม่มีเพลง"]),
    ("Audio", ["音频", "오디오", "オーディオ", "เสียง"]),
    ("No broken songs found.", ["没有失效的歌曲。", "정리할 곡이 없습니다.", "無効な曲はありません。", "ไม่พบเพลงที่เสีย"]),
    ("Removed {n} broken songs from the library.", ["已从音乐库中清理 {n} 首失效歌曲。", "재생할 수 없는 {n}곡을 보관함에서 제거했습니다.", "無効な曲を {n} 曲、ライブラリから削除しました。", "นำเพลงที่เสีย {n} เพลงออกจากคลังเพลงแล้ว"]),
    ("Removed “{title}” from the library.", ["已从音乐库中移除“{title}”。", "“{title}”을(를) 보관함에서 제거했습니다.", "「{title}」をライブラリから削除しました。", "นำ “{title}” ออกจากคลังเพลงแล้ว"]),
    ("Could not play this track", ["无法播放这首歌", "이 곡을 재생할 수 없습니다", "この曲を再生できません", "เล่นเพลงนี้ไม่ได้"]),
    ("Could not register with Windows media controls:", ["无法注册 Windows 媒体控件：", "Windows 미디어 컨트롤에 등록할 수 없습니다:", "Windows のメディアコントロールに登録できません:", "ลงทะเบียนกับตัวควบคุมสื่อของ Windows ไม่ได้:"]),
    ("Instrumental track.", ["纯音乐。", "가사가 없는 연주곡입니다.", "インストゥルメンタル曲です。", "เพลงบรรเลง"]),
    ("No lyrics for this track yet.", ["这首歌暂无歌词。", "이 곡에는 아직 가사가 없습니다.", "この曲の歌詞はまだありません。", "เพลงนี้ยังไม่มีเนื้อเพลง"]),
    ("Added {n} tracks.", ["已添加 {n} 首歌曲。", "{n}곡을 추가했습니다.", "{n} 曲を追加しました。", "เพิ่ม {n} เพลงแล้ว"]),
    ("{n} files could not be read.", ["{n} 个文件无法读取。", "파일 {n}개를 읽을 수 없습니다.", "{n} 個のファイルを読み取れませんでした。", "อ่านไม่ได้ {n} ไฟล์"]),
    ("Import failed:", ["导入失败：", "가져오기 실패:", "インポートに失敗しました:", "นำเข้าไม่สำเร็จ:"]),
    ("Loading lyrics…", ["正在加载歌词…", "가사를 불러오는 중…", "歌詞を読み込み中…", "กำลังโหลดเนื้อเพลง…"]),
    ("Your library is empty.", ["音乐库还没有歌曲。", "보관함이 비어 있습니다.", "ライブラリは空です。", "คลังเพลงว่างเปล่า"]),
    ("Added “{title}” to “{name}”.", ["已将“{title}”添加到“{name}”。", "“{title}”을(를) “{name}”에 추가했습니다.", "「{title}」を「{name}」に追加しました。", "เพิ่ม “{title}” ลงใน “{name}” แล้ว"]),
    ("Out · {khz} kHz · {ch} ch", ["输出 · {khz} kHz · {ch} 声道", "출력 · {khz} kHz · {ch}채널", "出力 · {khz} kHz · {ch} ch", "เอาต์พุต · {khz} kHz · {ch} แชนเนล"]),
    ("1 track", ["1 首", "1곡", "1 曲", "1 เพลง"]),
    ("{n} tracks", ["{n} 首", "{n}곡", "{n} 曲", "{n} เพลง"]),
    ("Unknown title", ["未知歌曲", "알 수 없는 제목", "タイトル不明", "ไม่ทราบชื่อเพลง"]),
    ("Unknown artist", ["未知歌手", "알 수 없는 아티스트", "アーティスト不明", "ไม่ทราบศิลปิน"]),
    ("No audio device available", ["没有可用的音频设备", "사용할 수 있는 오디오 장치가 없습니다", "使用できるオーディオデバイスがありません", "ไม่มีอุปกรณ์เสียงที่ใช้ได้"]),
    ("Could not open the audio device:", ["无法打开音频设备：", "오디오 장치를 열 수 없습니다:", "オーディオデバイスを開けません:", "เปิดอุปกรณ์เสียงไม่ได้:"]),
    ("Could not open file:", ["无法打开文件：", "파일을 열 수 없습니다:", "ファイルを開けません:", "เปิดไฟล์ไม่ได้:"]),
    ("Could not decode:", ["无法解码：", "디코딩할 수 없습니다:", "デコードできません:", "ถอดรหัสไม่ได้:"]),
    ("Could not seek:", ["无法跳转：", "탐색할 수 없습니다:", "シークできません:", "ข้ามตำแหน่งไม่ได้:"]),
    ("Could not seek", ["无法跳转", "탐색할 수 없습니다", "シークできません", "ข้ามตำแหน่งไม่ได้"]),
];
