//! The interface's language: Simplified Chinese and English.
//!
//! The chrome is written in English and read through [`t`], which returns the
//! current language's wording for the strings it knows and the original for
//! the ones it does not -- so a surface this file has not covered yet still
//! renders, in English, and surfaces can be translated a file at a time.
//!
//! Keys are the English strings themselves rather than message ids: the call
//! site stays readable, and an untranslated key degrades to exactly the text
//! it was before. Strings a `format!` composes translate their fixed parts
//! (and keep the user's values outside the translation), never the whole
//! template, so a changed number cannot desync a keyed sentence.
//!
//! Which language is in force is one atomic byte, not a gpui `Global`: strings
//! are translated where they are drawn, on the main thread, but also in
//! helpers a test calls, and no entity should have to be reachable for a
//! label to come out in the right language.

use std::sync::atomic::{AtomicU8, Ordering};

/// The languages the interface speaks, in the order the picker lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    SimplifiedChinese,
    English,
}

impl Default for Language {
    /// Simplified Chinese, except under `cfg(test)`: the tests read the chrome
    /// their assertions were written against, and a process-global the tests
    /// cannot isolate stays on the language every one of them assumes.
    /// A test that wants a specific language sets it with [`set_language`].
    fn default() -> Self {
        if cfg!(test) {
            Self::English
        } else {
            Self::SimplifiedChinese
        }
    }
}

impl Language {
    pub(crate) const ALL: [Self; 2] = [Self::SimplifiedChinese, Self::English];

    /// The name as its speakers write it. Deliberately not translated: a
    /// language picker lists each option in itself.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::SimplifiedChinese => "简体中文",
            Self::English => "English",
        }
    }

    /// How the language is written to `profiles.toml`: BCP 47, a name rather
    /// than a number, so the file stays readable and an unknown one reads as
    /// the default.
    pub(crate) fn stored_id(self) -> &'static str {
        match self {
            Self::SimplifiedChinese => "zh-Hans",
            Self::English => "en",
        }
    }

    pub(crate) fn from_stored_id(id: &str) -> Option<Self> {
        match id {
            "zh-Hans" => Some(Self::SimplifiedChinese),
            "en" => Some(Self::English),
            _ => None,
        }
    }
}

/// 0 is Simplified Chinese and 1 is English; anything else reads as
/// Simplified Chinese. Starts on [`Language::default`], which under test is
/// English -- the tests read the chrome their assertions were written
/// against -- and at runtime is the default language.
static LANGUAGE: AtomicU8 = AtomicU8::new(if cfg!(test) { 1 } else { 0 });

pub(crate) fn language() -> Language {
    match LANGUAGE.load(Ordering::Relaxed) {
        1 => Language::English,
        _ => Language::SimplifiedChinese,
    }
}

pub(crate) fn set_language(language: Language) {
    LANGUAGE.store(
        match language {
            Language::SimplifiedChinese => 0,
            Language::English => 1,
        },
        Ordering::Relaxed,
    );
}

/// The wording of a chrome string in the current language. Untranslated text
/// comes back exactly as it went in, so coverage can grow a file at a time.
///
/// Named `tr` rather than `t` because nearly every render in this codebase
/// holds its `Theme` in a binding called `t`, which would shadow the function
/// where it is most needed.
pub(crate) fn tr(text: &'static str) -> &'static str {
    match language() {
        Language::English => text,
        Language::SimplifiedChinese => translate(text),
    }
}

/// [`tr`] for a string built at run time, such as a label assembled from a
/// name. A template that is not its own key comes back as it went in, so a
/// label carrying a table or a connection's name is safe to hand over.
pub(crate) fn tr_owned(text: &str) -> String {
    match language() {
        Language::English => text.to_string(),
        Language::SimplifiedChinese => translate(text).to_string(),
    }
}

/// Simplified Chinese, keyed by the English text. Kept in one `match` so the
/// compiler picks the lookup and a duplicated key is a compile error.
fn translate(text: &str) -> &str {
    match text {
        // Menus (main.rs).
        "Settings…" => "设置…",
        "Quit dbdelve" => "退出 dbdelve",
        "File" => "文件",
        "New Query" => "新建查询",
        "New query" => "新建查询",
        "New Connection" => "新建连接",
        "New Project" => "新建项目",
        "Import from" => "从",
        "Import Rows…" => "导入行…",
        "Import Rows from Clipboard…" => "从剪贴板导入行…",
        "Save Query" => "保存查询",
        "Close Tab" => "关闭标签页",
        "Disconnect" => "断开连接",
        "Query" => "查询",
        "Run" => "运行",
        "Cancel" => "取消",
        "View" => "视图",
        "Toggle Sidebar" => "切换侧边栏",
        "Hide sidebar" => "隐藏侧边栏",
        "Show sidebar" => "显示侧边栏",
        "Toggle Row Panel" => "切换行面板",
        "Toggle Row Panel Edit Mode" => "切换行面板编辑模式",
        "Toggle Data / Structure" => "切换数据 / 结构",
        "Zoom In" => "放大",
        "Zoom Out" => "缩小",
        "Reset Zoom" => "重置缩放",
        "Select Database…" => "选择数据库…",
        "Select Theme…" => "选择主题…",
        "Window" => "窗口",
        "Minimize" => "最小化",
        "Help" => "帮助",
        "Copy Diagnostics" => "复制诊断信息",
        "Open Logs Folder" => "打开日志文件夹",

        // Shared chrome (ui.rs).
        "Reconnect" => "重新连接",
        "Read-only" => "只读",
        "Read-write" => "读写",
        "Full" => "完全",
        "available" => "可用",
        "None" => "无",
        "row" => "行",
        "rows" => "行",
        "of" => "/",
        "moments" => "刚刚",

        // Settings panel (settings_panel.rs).
        "Settings" => "设置",
        "Close" => "关闭",
        "General" => "通用",
        "Appearance" => "外观",
        "Fonts" => "字体",
        "Keyboard" => "快捷键",
        "Results, sorting and updates" => "结果、排序与更新",
        "Theme, glass and titlebar" => "主题、毛玻璃与标题栏",
        "Faces and sizes" => "字体与字号",
        "Shortcuts" => "键盘快捷键",
        "How much a query brings back, how a header click sorts, whether DBDelve looks for a new release, and how much it logs." => {
            "查询返回多少行、点击表头如何排序、DBDelve 是否检查新版本，以及日志记录多少内容。"
        }
        "What DBDelve looks like, and how much of the desktop shows through it." => {
            "DBDelve 的外观，以及桌面透出多少。"
        }
        "The chrome, the editor and the grid each have their own face and size." => {
            "界面、编辑器和结果网格各有自己的字体与字号。"
        }
        "Every action you can bind. A change takes effect the next time DBDelve starts." => {
            "所有可绑定快捷键的操作。更改在下次启动 DBDelve 时生效。"
        }
        "No settings match" => "没有匹配的设置",
        "Try another word." => "换个词试试。",
        "Language" => "语言",
        "The language the interface reads." => "界面显示所用的语言。",
        "Results" => "结果",
        "Editor" => "编辑器",
        "Updates" => "更新",
        "Diagnostics" => "诊断",
        "Theme" => "主题",
        "Faces" => "字体",
        "Row limit" => "行数上限",
        "The most rows a new tab keeps from one statement. Tabs already open keep theirs." => {
            "新标签页从一条语句最多保留的行数。已打开的标签页保持各自的设置。"
        }
        "Default sorting" => "默认排序方式",
        "How a new tab sorts on a header click. Server runs the query again, sorted by the database; Client reorders the rows already loaded, so a table sorts only the page on screen. Tabs already open keep theirs; each can be switched from its status bar." => {
            "新标签页点击表头时的排序方式。“服务器”重新执行查询，由数据库排序；“客户端”只重排已加载的行，因此一张表只会排序屏幕上的这一页。已打开的标签页保持各自的设置；每个标签页可在其状态栏中切换。"
        }
        "Qualify table names" => "补全时带模式名",
        "Completing a table name inserts it with its schema, as schema.table." => {
            "补全表名时连同其模式一起插入，形如 schema.table。"
        }
        "Check for updates" => "检查更新",
        "One request to GitHub at launch to see whether a newer release exists. Nothing is sent about you or your databases." => {
            "启动时向 GitHub 发送一次请求，检查是否有新版本。不会发送关于你或你数据库的任何信息。"
        }
        "Verbose logging" => "详细日志",
        "Adds hostnames, database names, connection errors (which can include the username) and database drivers' own messages to the log, from the moment it is switched on. Driver messages aren't filtered and can contain anything the server sends. Open Logs Folder in the Help menu shows the files." => {
            "开启后，日志会额外记录主机名、数据库名、连接错误（可能包含用户名）以及数据库驱动自己的消息。驱动消息不做过滤，可能包含服务器发来的任何内容。“帮助”菜单中的“打开日志文件夹”可查看这些文件。"
        }
        "Match system appearance" => "跟随系统外观",
        "Switch themes when the system turns light or dark." => {
            "系统切换浅色或深色时自动切换主题。"
        }
        "Moving through the list previews each theme." => "在列表中移动时会预览每个主题。",
        "Dark theme" => "深色主题",
        "Light theme" => "浅色主题",

        // Editor placeholders by syntax (db/mod.rs) and the copy-plan tooltip.
        "Write SQL…" => "编写 SQL…",
        "Write a query, like db.collection.find({})…" => "编写查询，如 db.collection.find({})…",
        "Write a command, like GET key…" => "编写命令，如 GET key…",
        "Copy plan" => "复制执行计划",
        "Paste Rows…" => "粘贴行…",

        // Palette commands, pickers and search-box placeholders (palette.rs).
        "Cancel export" => "取消导出",
        "Chrome font…" => "界面字体…",
        "Copy results as TSV" => "将结果复制为 TSV",
        "Copy row" => "复制行",
        "Count rows" => "统计行数",
        "Delete a project…" => "删除项目…",
        "Delete a saved query…" => "删除已保存查询…",
        "Delete project…" => "删除项目…",
        "Delete row…" => "删除行…",
        "Delete saved query…" => "删除已保存查询…",
        "Delete this project?" => "删除此项目？",
        "Discard edits" => "丢弃修改",
        "Duplicate connection…" => "复制连接…",
        "Edit connection…" => "编辑连接…",
        "Editor font…" => "编辑器字体…",
        "Export results as CSV…" => "将结果导出为 CSV…",
        "Export results as JSON…" => "将结果导出为 JSON…",
        "Export results as SQL…" => "将结果导出为 SQL…",
        "Filter rows…" => "筛选行…",
        "Focus results" => "聚焦结果",
        "Follow foreign key" => "跟随外键",
        "Go to a column…" => "跳转到列…",
        "Go to column…" => "跳转到列…",
        "Grid font…" => "网格字体…",
        "Import a theme…" => "导入主题…",
        "Import connections from DBeaver…" => "从 DBeaver 导入连接…",
        "Import connections from TablePlus…" => "从 TablePlus 导入连接…",
        "Insert…" => "插入…",
        "Most rows" => "行数最多",
        "Move connection to a project…" => "将连接移动到项目…",
        "Move to a project…" => "移动到项目…",
        "Name the new project…" => "为新项目命名…",
        "Next result" => "下一个结果",
        "Open a referencing table…" => "打开引用此表的表…",
        "Open data file (CSV, Excel, Parquet, JSON)…" => {
            "打开数据文件（CSV、Excel、Parquet、JSON）…"
        }
        "Open SQL file…" => "打开 SQL 文件…",
        "Pick a dark theme…" => "选择深色主题…",
        "Pick a font…" => "选择字体…",
        "Pick a light theme…" => "选择浅色主题…",
        "Pick a theme…" => "选择主题…",
        "Pick an action…" => "选择操作…",
        "Pick an engine…" => "选择引擎…",
        "Previous result" => "上一个结果",
        "Query history…" => "查询历史…",
        "Refresh structure" => "刷新结构",
        "Remove connection…" => "移除连接…",
        "Remove this connection?" => "移除此连接？",
        "Rename a project…" => "重命名项目…",
        "Rename project…" => "重命名项目…",
        "Rename query…" => "重命名查询…",
        "Rename the project…" => "重命名该项目…",
        "Reset editor zoom" => "重置编辑器缩放",
        "Save query…" => "保存查询…",
        "Select schema…" => "选择模式…",
        "Set cell to NULL" => "将单元格设为 NULL",
        "Set cell to default" => "将单元格设为默认值",
        "Set cell to empty" => "将单元格设为空",
        "Set row limit…" => "设置行数上限…",
        "Set the row limit…" => "设置行数上限…",
        "Show data" => "显示数据",
        "Show messages" => "显示消息",
        "Show plan" => "显示执行计划",
        "Show result" => "显示结果",
        "Show references…" => "查看引用…",
        "Sort on the client" => "在客户端排序",
        "Sort on the server" => "在服务器排序",
        "stale rows" => "过期行",
        "Switch connection…" => "切换连接…",
        "Switch database…" => "切换数据库…",
        "Switch schema…" => "切换模式…",
        "Newest" => "最新",
        "Slowest" => "最慢",
        "Names no SQL dialect" => "未指明 SQL 方言",
        "Names no connection string" => "未指明连接字符串",
        "Generic SQL has no driver of its own; connect through ODBC." => {
            "通用 SQL 没有自己的驱动，请通过 ODBC 连接。"
        }

        // Keyboard settings tab: registry labels (keybindings.rs) whose
        // spelling differs from the lowercase or ellipsized command rows.
        "Copy Results" => "复制结果",
        "Copy Row" => "复制行",
        "Copy Row as Text" => "将行复制为文本",
        "Copy Row as CSV" => "将行复制为 CSV",
        "Copy Row as CSV with Header" => "将行复制为 CSV（含表头）",
        "Copy Row as JSON" => "将行复制为 JSON",
        "Copy Row as INSERT SQL" => "将行复制为 INSERT SQL",
        "Set Cell to Default" => "将单元格设为默认值",
        "Set Cell to Empty" => "将单元格设为空",
        "Hide Column" => "隐藏列",
        "Pin or Unpin Column" => "固定/取消固定列",
        "Show All Columns" => "显示所有列",
        "Sort by Column" => "按列排序",
        "Follow Foreign Key" => "跟随外键",
        "Show References" => "查看引用",
        "Delete Row" => "删除行",
        "Discard Edits" => "丢弃修改",
        "Next Edit" => "下一处修改",
        "Previous Edit" => "上一处修改",
        "Import Connections from DBeaver" => "从 DBeaver 导入连接",
        "Import Connections from TablePlus" => "从 TablePlus 导入连接",

        // TLS explanations and certificate errors (tls.rs), folder and project
        // naming refusals, help notices and the clipboard limit.
        "Never encrypted." => "不加密。",
        "Encrypted when the server offers it. The certificate is not checked." => {
            "服务器提供加密时加密。不检查证书。"
        }
        "Always encrypted. The certificate is not checked." => "始终加密。不检查证书。",
        "The certificate must be signed by a trusted authority. Its host name is not checked." => {
            "证书必须由受信任的机构签署。不检查其主机名。"
        }
        "The certificate must be signed by a trusted authority and issued for this host." => {
            "证书必须由受信任的机构签署，且签发给此主机。"
        }
        "sslmode=allow is not supported: the driver cannot try plaintext before TLS." => {
            "不支持 sslmode=allow：驱动无法在 TLS 之前先尝试明文连接。"
        }
        "Could not read the system certificates: " => "无法读取系统证书：",
        "The system holds no certificate authorities." => "系统没有可用的证书机构。",
        "A folder needs a name." => "文件夹需要一个名称。",
        "A project needs a name." => "项目需要一个名称。",
        "There is no logs folder: the home directory is not set." => {
            "没有日志文件夹：未设置主目录。"
        }
        "Diagnostics copied. Remove anything sensitive before posting." => {
            "诊断信息已复制。发布前请移除其中的敏感内容。"
        }
        "Reset to default. Restart dbdelve for it to take effect." => {
            "已重置为默认。重启 dbdelve 后生效。"
        }
        "Table output exceeds 16 MiB. Copy as TSV/CSV or export to a file." => {
            "表格输出超过 16 MiB。请改为复制为 TSV/CSV 或导出到文件。"
        }
        "Used while the system is light." => "系统为浅色时使用。",
        "Used while the system is dark." => "系统为深色时使用。",
        "Opacity" => "不透明度",
        "Everything else is relative to this. The chrome, the editor and the results grid are tints over the frost set here, so they move with it rather than being set apiece." => {
            "其余一切都相对此值而定。界面、编辑器和结果网格都是覆盖在此毛玻璃之上的着色，因此随它一起变化，而不是各自单独设置。"
        }
        "Color the titlebar" => "标题栏着色",
        "Paint the titlebar in the connection's color." => "用连接的颜色为标题栏着色。",
        "Chrome" => "界面",
        "Sidebar, tabs, titlebar and status bar." => "侧边栏、标签页、标题栏和状态栏。",
        "The query buffer and the other views that show code." => {
            "查询缓冲区以及其他显示代码的视图。"
        }
        "Grid" => "网格",
        "Result cells, their headers and the row inspector." => "结果单元格、表头和行检查器。",
        "Glass themes only." => "仅限毛玻璃主题。",
        "Server" => "服务器",
        "Client" => "客户端",
        "Reset" => "重置",
        "Reset to" => "重置为",
        "Press any key… (Esc to cancel)" => "按下任意键…（Esc 取消）",
        "Unbound" => "未绑定",
        "Edit" => "编辑",
        "Everywhere" => "所有位置",
        "Palette" => "命令面板",
        "Explorer" => "侧边栏",
        "Results grid" => "结果网格",
        "Connection form" => "连接表单",
        "Dialogs" => "对话框",

        // Keybinding labels (keybindings.rs), shown in Settings > Keyboard.
        "Run Query" => "运行查询",
        "Explain Query" => "解释查询",
        "Format Query" => "格式化查询",
        "Apply Edits" => "应用修改",
        "Rename Query Tab" => "重命名查询标签页",
        "New Query Tab" => "新建查询标签页",
        "Refresh Rows" => "刷新行",

        // Palette rows (palette.rs). Labels go through `command`, which looks
        // them up whole; hints are stored in English as markers and translated
        // only where they are drawn.
        "Show structure" => "显示结构",
        "Refresh rows" => "刷新行",
        "Add filter" => "添加筛选",
        "Clear filter" => "清除筛选",
        "Run query" => "运行查询",
        "Format query" => "格式化查询",
        "Cancel query" => "取消查询",
        "Select theme…" => "选择主题…",
        "Copy diagnostics" => "复制诊断",
        "Open logs folder" => "打开日志文件夹",
        "Move tab left" => "左移标签页",
        "Move tab right" => "右移标签页",
        "Next connection" => "下一个连接",
        "Previous connection" => "上一个连接",
        "Cycle access level" => "切换访问级别",
        "Select database…" => "选择数据库…",
        "Toggle sidebar" => "切换侧边栏",
        "Focus sidebar" => "聚焦侧边栏",
        "Toggle row panel" => "切换行面板",
        "Toggle row panel edit mode" => "切换行面板编辑模式",

        // Palette row hints and footer hints (palette.rs).
        "table" => "表",
        "partitioned table" => "分区表",
        "view" => "视图",
        "materialized view" => "物化视图",
        "foreign table" => "外部表",
        "dictionary" => "字典",
        "function" => "函数",
        "procedure" => "存储过程",
        "scratch" => "草稿",
        "query" => "查询",
        "open" => "已打开",
        "current" => "当前",
        "active" => "活动",
        "imported" => "已导入",
        "Navigate" => "导航",
        "Scope" => "范围",
        "Status" => "状态",
        "Access level" => "访问级别",
        "Explain Analyze" => "解释并分析",
        "print query plan" => "打印查询计划",
        "run query and print query plan" => "运行查询并打印查询计划",
        "Move" => "移动",
        "Remove" => "移除",
        "Next page" => "下一页",

        // Sidebar categories (explorer.rs).
        "Tables" => "表",
        "Partitioned Tables" => "分区表",
        "Views" => "视图",
        "Materialized Views" => "物化视图",
        "Foreign Tables" => "外部表",
        "Dictionaries" => "字典",
        "Functions" => "函数",
        "Procedures" => "存储过程",

        // MongoDB explain summary (explain.rs). The Postgres plan words come
        // from the server and are matched on, so they stay as they are.
        "Documents returned" => "返回的文档数",
        "Keys examined" => "检查的索引键数",
        "Documents examined" => "检查的文档数",

        // Filter operator dropdown rows (filter.rs): the symbol plus the word.
        "= equals" => "= 等于",
        "!= not equals" => "!= 不等于",
        "> greater than" => "> 大于",
        ">= greater or equal" => ">= 大于等于",
        "< less than" => "< 小于",
        "<= less or equal" => "<= 小于等于",
        "LIKE %..% contains" => "LIKE %..% 包含",
        "NOT LIKE %..% not contains" => "NOT LIKE %..% 不包含",
        "LIKE ..% starts with" => "LIKE ..% 以…开头",
        "LIKE %.. ends with" => "LIKE %.. 以…结尾",
        "IN (..) in list" => "IN (..) 在列表中",
        "NOT IN (..) not in list" => "NOT IN (..) 不在列表中",
        "BETWEEN between" => "BETWEEN 介于",
        "~ matches regex" => "~ 匹配正则",
        "contains" => "包含",
        "not contains" => "不包含",
        "starts with" => "以…开头",
        "ends with" => "以…结尾",
        "is null" => "为空值",
        "is not null" => "不为空值",
        "in" => "在列表中",
        "not in" => "不在列表中",
        "between" => "介于",
        "regex" => "正则",
        "is NULL" => "为 NULL",
        "is not NULL" => "不为 NULL",
        "is empty" => "为空字符串",
        "is not empty" => "不为空字符串",

        // What a cancel costs, under the results (db/target.rs).
        "A cancel through a plugin driver may abort the transaction it lands in." => {
            "通过插件驱动取消，可能中止它所在的事务。"
        }
        "The mutation keeps running in the background; KILL MUTATION stops it." => {
            "变更会在后台继续运行；用 KILL MUTATION 停止它。"
        }
        "A cancel aborts the transaction it lands in: if one was open, it refuses every statement until a ROLLBACK." => {
            "取消会中止它所在的事务：如果当时有事务打开，服务器会拒绝后续所有语句，直到 ROLLBACK。"
        }
        "If the statement was inside a transaction, SQLite rolled the whole transaction back." => {
            "如果该语句在事务内，SQLite 会回滚整个事务。"
        }
        "If the statement was inside a transaction, Turso will not commit it: the COMMIT fails and the transaction is rolled back." => {
            "如果该语句在事务内，Turso 不会提交它：COMMIT 会失败，事务被回滚。"
        }
        "A cancel aborts the transaction it lands in: if one was open, it refuses every statement until a ROLLBACK, and a COMMIT rolls it back." => {
            "取消会中止它所在的事务：如果当时有事务打开，服务器会拒绝后续所有语句，直到 ROLLBACK；而 COMMIT 会回滚该事务。"
        }
        "A cancel closes the session it lands on: a MULTI or WATCH it held is gone, and the next command opens a new one." => {
            "取消会关闭它所在的会话：其中持有的 MULTI 或 WATCH 随之消失，下一个命令会打开新的会话。"
        }
        "ClickHouse has no transaction to roll back: what the statement had already written stays." => {
            "ClickHouse 没有可回滚的事务：该语句已写入的内容会保留。"
        }

        // Cancellation and connection-lifecycle sentences (db/*).
        "Cancelled before it was sent." => "取消时语句尚未发送。",
        "The connection is unavailable after an earlier internal failure." => {
            "因此前发生了内部故障，该连接已不可用。"
        }
        "The transaction the batch opened was rolled back; nothing it wrote remains." => {
            "批处理打开的事务已回滚；它写入的内容均已作废。"
        }
        "The transaction the batch opened is still open: the rollback failed too." => {
            "批处理打开的事务仍未结束：回滚也失败了。"
        }
        "The transaction was rolled back: nothing the batch wrote remains." => {
            "事务已回滚：批处理写入的内容均已作废。"
        }
        "The transaction the batch began is still open." => "批处理开启的事务尚未结束。",
        "The transaction that was open before this statement was rolled back, and everything written in it is gone." => {
            "此语句之前打开的事务已回滚，其中写入的内容全部丢失。"
        }
        "The transaction did not commit: nothing the batch wrote remains." => {
            "事务未提交：批处理写入的内容均已作废。"
        }
        "Nothing the batch wrote remains, and the transaction open before it still is." => {
            "批处理写入的内容均已作废，而之前打开的事务仍然保持打开。"
        }
        "A transaction is open on this connection, so the schema was not switched." => {
            "此连接上有一个事务尚未结束，因此未切换模式。"
        }

        // Connection URL validation (db/*).
        "Connection URL is invalid" => "连接 URL 无效",
        "Connection URL does not name a database file." => "连接 URL 未指明数据库文件。",
        "Connection URL does not contain a host." => "连接 URL 未包含主机。",
        "Connection URL contains a Unix socket host." => "连接 URL 使用了 Unix 套接字主机。",
        "Connection URL contains more than one host." => "连接 URL 包含了不止一个主机。",
        "Connection URL does not contain a username." => "连接 URL 未包含用户名。",
        "Connection URL password is not valid UTF-8." => "连接 URL 中的密码不是有效的 UTF-8 文本。",
        "Connection URL does not name a host and port." => "连接 URL 未指明主机和端口。",
        "Connection URL does not name a host." => "连接 URL 未指明主机。",
        "Connection URL sets tls=false beside options for TLS." => {
            "连接 URL 设置了 tls=false，同时又带有 TLS 相关选项。"
        }
        "A port belongs in the host list for a seed list, and an SRV name takes none." => {
            "端口应写在种子列表的主机列表里，SRV 名称则不能带端口。"
        }
        "Connection URL is rediss:// but sets sslmode=disable." => {
            "连接 URL 使用 rediss:// 却设置了 sslmode=disable。"
        }
        "Connection URL is rediss:// but sets sslmode=prefer, which can fall back to plaintext." => {
            "连接 URL 使用 rediss:// 却设置了 sslmode=prefer，后者可能回落为明文连接。"
        }

        // Connection and store notes (db/*, store.rs).
        "No database is selected, so `db` names none." => {
            "未选择数据库，因此 `db` 不指向任何数据库。"
        }
        "A write failed." => "一次写入失败。",
        "The MULTI it opened was discarded." => "它打开的 MULTI 已被丢弃。",
        "The session was closed to drop the MULTI it opened." => {
            "为丢弃它打开的 MULTI，会话已关闭。"
        }
        "DuckDB named no current database." => "DuckDB 未指明当前数据库。",
        "Catalog query returned no database_name." => "目录查询没有返回 database_name。",
        "A value could not be rendered as text." => "某个值无法渲染为文本。",
        "The keychain password is not valid text." => "钥匙串中的密码不是有效文本。",
        "An atomic no-overwrite query rename is unavailable on this platform." => {
            "此平台不支持原子性的不覆盖查询重命名。"
        }
        "No ssh executable was found." => "未找到 ssh 可执行文件。",
        "The password command printed something that is not text." => {
            "密码命令输出的内容不是文本。"
        }
        "The password command printed nothing." => "密码命令没有输出任何内容。",
        "Previous page" => "上一页",
        "Copy Row As" => "将行复制为",
        "Copy Rows As" => "将多行复制为",
        "Unpin Column" => "取消固定列",
        "Pin Column to the Left" => "固定列到左侧",
        "Set Value to NULL" => "将值设为 NULL",
        "Set Value to Empty" => "将值设为空",
        "Set Value to Default" => "将值设为默认值",
        "Map a column" => "映射一列",
        "New project" => "新建项目",
        "Choose the project they join…" => "请选择它们要加入的项目…",
        "Expires after must be a whole number of seconds." => "过期时间必须是整数秒。",
        "Unbalanced quotes in the command." => "命令中的引号不配对。",

        // MQL parse errors (mql.rs), translated at the error() chokepoint; the
        // sentences that interpolate a token stay as written.
        "The grammar failed to load" => "语法规则加载失败",
        "The parser gave up" => "解析器已放弃",
        "The statement ends before it is complete" => "语句在结束前就中断了",
        "There is no statement here" => "这里没有语句",
        "An array has an empty slot here" => "数组中有一个空槽位",
        "This string holds half a surrogate pair, which is no character" => {
            "该字符串含有半个代理对，不是一个有效字符"
        }
        "A string ends in a lone `\\`" => "字符串以孤立的 `\\` 结尾",
        "A binary subtype is a number from 0 to 255" => "二进制子类型是 0 到 255 之间的数字",
        "A timestamp's `t` and `i` are whole numbers from 0 to 4294967295" => {
            "时间戳的 `t` 和 `i` 是 0 到 4294967295 之间的整数"
        }
        "Explain takes one find, aggregate, countDocuments or distinct statement." => {
            "Explain 只接受 find、aggregate、countDocuments 或 distinct 语句。"
        }
        "The statement already asks for a plan." => "语句已经请求了执行计划。",
        "Only a statement that reads can be explained." => "只有读取语句才能被解释。",
        "There are no edits to apply." => "没有可应用的修改。",
        "There is nothing in this row to insert." => "这一行没有可插入的内容。",
        "There are no rows to insert." => "没有可插入的行。",
        "Not formatting: a statement in the buffer does not parse." => {
            "无法格式化：缓冲区中的语句无法解析。"
        }
        "Not formatting: the new layout would read as different statements." => {
            "无法格式化：新排版会被读成不同的语句。"
        }
        "Refresh Schema" => "刷新模式",
        "Next Tab" => "下一个标签页",
        "Previous Tab" => "上一个标签页",
        "Next Connection" => "下一个连接",
        "Previous Connection" => "上一个连接",
        "Dismiss" => "关闭",
        "Select Theme" => "选择主题",
        "Select Database" => "选择数据库",
        "Open Settings" => "打开设置",
        "Go to Object" => "跳转到对象",
        "Go to Column" => "跳转到列",
        "Command Palette" => "命令面板",
        "Switch Connection" => "切换连接",
        "Search Everything" => "全局搜索",
        "Cycle Access Level" => "循环切换访问级别",
        "Palette: Previous Row" => "命令面板：上一行",
        "Palette: Next Row" => "命令面板：下一行",
        "Palette: Next Scope" => "命令面板：下一个范围",
        "Palette: Previous Scope" => "命令面板：上一个范围",
        "Palette: Arrow to Previous Scope" => "命令面板：方向键切换到上一个范围",
        "Palette: Arrow to Next Scope" => "命令面板：方向键切换到下一个范围",
        "Palette: Row Actions" => "命令面板：行操作",
        "Palette: Cycle History Status" => "命令面板：循环切换历史状态",
        "Palette: Cycle History Sort" => "命令面板：循环切换历史排序",
        "Edit Cell" => "编辑单元格",
        "Copy" => "复制",
        "Copy Cell" => "复制单元格",
        "Set Cell to NULL" => "将单元格设为 NULL",
        "Accept Completion" => "接受补全",
        "Toggle Line Comment" => "切换行注释",
        "Connect or Save Connection" => "连接或保存连接",
        "Dialog: Press Selected Button" => "对话框：按下所选按钮",
        "Dialog: Tick Selected Box" => "对话框：勾选所选复选框",
        "Dialog: Previous Button" => "对话框：上一个按钮",
        "Dialog: Next Button" => "对话框：下一个按钮",
        "Toggle Editor / Results Focus" => "切换编辑器 / 结果焦点",
        "Focus Sidebar" => "聚焦侧边栏",
        "Collapse All Schemas" => "折叠全部模式",
        "Expand All Schemas" => "展开全部模式",
        "Sidebar: Open Selected" => "侧边栏：打开所选项",
        "Minimize Window" => "最小化窗口",
        "Cancel Query" => "取消查询",
        "Move Tab Left" => "左移标签页",
        "Move Tab Right" => "右移标签页",
        "Show Completions" => "显示补全",
        "Access Level: Read-only" => "访问级别：只读",
        "Access Level: Read-write" => "访问级别：读写",
        "Access Level: Full" => "访问级别：完全",
        "Reset Silenced Confirmations" => "重置已静默的确认",
        "Next Result" => "下一个结果",
        "Previous Result" => "上一个结果",
        "Toggle Messages" => "切换消息面板",
        "Copy Plan" => "复制执行计划",
        "Next Page" => "下一页",
        "Previous Page" => "上一页",
        "Clear Filter" => "清除筛选",
        "Add Filter" => "添加筛选",
        "Toggle Join Type" => "切换连接类型",
        "Insert" => "插入",
        "Import Rows" => "导入行",
        "Import Rows from Clipboard" => "从剪贴板导入行",

        // Editor, filter bar, tabs and status bars (views.rs).
        "Cut" => "剪切",
        "Paste" => "粘贴",
        "Select All" => "全选",
        "Open a table from the sidebar, or start a new query." => {
            "从侧边栏打开一张表，或开始一条新查询。"
        }
        "Column…" => "列…",
        "Remove filter" => "移除筛选",
        "AND or OR" => "AND 或 OR",
        "A field left blank is left out, so the column keeps its default." => {
            "留空的字段不会出现在语句里，该列将使用其默认值。"
        }
        "Function" => "函数",
        "Procedure" => "过程",
        "Still waiting on server…" => "仍在等待服务器…",
        "Cancelling…" => "正在取消…",
        "runs the selection or statement under the cursor" => "运行选中的内容或光标所在的语句",
        "Query completed. Server row count: " => "查询完成。服务器行数：",
        "Query completed." => "查询完成。",
        "Result" => "结果",
        "Messages" => "消息",
        "queued" => "排队中",
        "running" => "运行中",
        "failed" => "失败",
        "Paste rows" => "粘贴行",
        "or" => "或",
        "import a file…" => "导入文件…",
        "Empty" => "空字符串",
        "Show the row panel" => "展开行面板",
        "Hide the row panel" => "折叠行面板",
        "Close the row panel" => "关闭行面板",
        "Done editing" => "结束编辑",
        "Edit this row" => "编辑这一行",
        "No matching columns" => "没有匹配的列",
        "Copy value" => "复制值",
        "No limit" => "无上限",
        "Custom" => "自定义",
        "Custom…" => "自定义…",
        "Loading structure…" => "正在加载结构…",
        "finishing…" => "收尾中…",
        "Refreshing" => "刷新中",
        "Running" => "运行中",
        "Sort" => "排序",
        "Close tab" => "关闭标签页",
        "Rename query" => "重命名查询",
        "Save query" => "保存查询",
        "Data" => "数据",
        "Plan" => "计划",
        "Insert in" => "插入到",
        "Explain" => "解释",
        "Structure" => "结构",

        // Command palette (palette.rs).
        "All" => "全部",
        "Commands" => "命令",
        "Objects" => "对象",
        "Queries" => "查询",
        "History" => "历史",
        "Connections" => "连接",
        "Search commands, tables, queries and connections…" => "搜索命令、表、查询和连接…",
        "Run a command…" => "运行一条命令…",
        "Go to a table, view or routine…" => "跳转到表、视图或例程…",
        "Open a saved query…" => "打开一条已保存的查询…",
        "Recall a statement you have run…" => "找回你运行过的一条语句…",
        "Switch to a connection…" => "切换到一条连接…",
        "Chrome font" => "界面字体",
        "Editor font" => "编辑器字体",
        "Grid font" => "网格字体",
        "Themes" => "主题",
        "Import theme" => "导入主题",
        "Databases" => "数据库",
        "Schemas" => "模式",
        "Columns" => "列",
        "Engines" => "引擎",
        "Project" => "项目",
        "Referenced by" => "被引用",
        "Delete query" => "删除查询",
        "Connection" => "连接",
        "Move to project" => "移动到项目",
        "Rename project" => "重命名项目",
        "Delete project" => "删除项目",
        "Remove connection" => "移除连接",
        "Switch" => "切换",
        "Open" => "打开",
        "Create" => "创建",
        "Select" => "选择",
        "Expand" => "展开",
        "Collapse" => "折叠",
        "Pick another name" => "换一个名字",
        "Name the project" => "为项目命名",
        "Type its name, then press Enter." => "输入名称，然后按 Enter。",
        "No themes found" => "没有找到主题",
        "Loading database objects…" => "正在加载数据库对象…",
        "They are listed here as soon as they arrive." => "它们一到就会列在这里。",
        "No" => "没有",
        "Show All to see every statement." => "选择“全部”以查看每一条语句。",
        "Connections are on hold" => "连接暂被挂起",
        "Choose where the imported connections go first." => "请先选择导入连接的去向。",
        "Press Tab to search another scope." => "按 Tab 搜索其他范围。",
        "No results" => "没有结果",
        "Try another word, or fewer letters of it." => "换个词，或少打几个字母试试。",
        "Try another word, or press Tab to search another scope." => {
            "换个词试试，或按 Tab 搜索其他范围。"
        }
        "Recent" => "最近",
        "No project" => "无项目",
        "Projects" => "项目",
        "Manage" => "管理",
        "Rows" => "行",
        "Cell" => "单元格",
        "Edits" => "修改",
        "Tab" => "标签页",
        "1 row" => "1 行",
        "affected" => "行受影响",
        "capped" => "已截断",
        "cancelled" => "已取消",
        "just now" => "刚刚",
        "m ago" => " 分钟前",
        "h ago" => " 小时前",
        "d ago" => " 天前",
        "yesterday" => "昨天",
        "Default" => "默认",
        "Could not check: " => "无法检查：",
        "new project" => "新项目",
        "Create project" => "创建项目",
        "its saved queries go too" => "其已保存的查询将一并删除",
        "its connections are kept" => "其中的连接会保留",

        // Welcome surface (workspace/welcome.rs).
        "Connect a database" => "连接一个数据库",
        "Welcome to DBDelve" => "欢迎使用 DBDelve",
        "Not a URL" => "不是 URL",
        "No connections yet" => "还没有连接",
        "Add connection" => "添加连接",

        // Connection form (connection_form.rs).
        "Paste a connection URL" => "粘贴连接 URL",
        "DSN or connection string" => "DSN 或连接字符串",
        "May use %HOSTNAME% %PORT% %USERNAME%" => "可使用 %HOSTNAME% %PORT% %USERNAME%",
        "System trust store" => "系统信任存储",
        "Host or ~/.ssh/config alias" => "主机或 ~/.ssh/config 别名",
        "SSH agent" => "SSH 代理",
        "SSH user" => "SSH 用户",
        "Account identifier" => "账户标识符",
        "Project name" => "项目名称",
        "Database file is required." => "必须填写数据库文件。",
        "Display name is required." => "必须填写显示名称。",
        "Statement timeout must be a whole number of seconds." => "语句超时必须是整数秒。",
        "Private key must be an absolute path to the key file." => "私钥必须是密钥文件的绝对路径。",
        "DSN or connection string is required." => "必须填写 DSN 或连接字符串。",
        "SSH host is required." => "必须填写 SSH 主机。",
        "SSH host must not start with '-'." => "SSH 主机不能以“-”开头。",
        "must be a number from 1 to 65535." => "必须是 1 到 65535 之间的数字。",
        "Identity file must be an absolute path to the key file." => {
            "身份文件必须是密钥文件的绝对路径。"
        }
        "Expires after" => "过期时间",

        // Form field labels (workspace/forms.rs), drawn through field_row.
        "Name" => "名称",
        "Database file" => "数据库文件",
        "Account" => "账户",
        "User" => "用户",
        "Private key file" => "私钥文件",
        "Database" => "数据库",
        "Warehouse" => "仓库",
        "Role" => "角色",
        "Host" => "主机",
        "SRV host" => "SRV 主机",
        "Password" => "密码",
        "Password command" => "密码命令",
        "Root certificate" => "根证书",
        "SSH tunnel" => "SSH 隧道",
        "SSH host" => "SSH 主机",
        "Identity file" => "身份文件",
        "Statement timeout" => "语句超时",
        "Optional" => "可选",
        "Generic SQL" => "通用 SQL",
        "There is no statement to explain." => "没有可解释的语句。",
        "Username" => "用户名",
        "Private key" => "私钥",
        "Port" => "端口",
        "SSH port" => "SSH 端口",
        "Required" => "必填",

        // Connection-form blank-field hints (db/spec.rs Hints, connection_form.rs
        // placeholders and from_the_service).
        "Named after the database" => "以数据库名命名",
        "Named after the host" => "以主机名命名",
        "Named after the file" => "以文件名命名",
        "Implied by the account" => "由账户推断",
        "Blank for a database in memory" => "留空则为内存数据库",
        "Database, else the service" => "数据库，否则由服务提供",
        "From the service" => "由服务提供",
        "Service" => "服务",
        "Service, else system trust store" => "由服务提供，否则用系统信任存储",
        "From the command" => "来自命令",
        "Unchanged" => "不更改",

        // Encryption explanations beside a service (connection_form.rs).
        "The mode the service or PGSSLMODE sets applies, even disable. If neither sets one, encrypted when the server offers it, without checking the certificate, and a root certificate needs Require or stricter." => {
            "应用服务或 PGSSLMODE 设置的模式（包括 disable）。两者都未设置时，服务器提供加密则加密，且不检查证书；根证书需要 Require 或更严格的模式。"
        }
        "Always encrypted. A root certificate from here, the service or PGSSLROOTCERT is checked as Verify CA. Without one, the certificate is not checked." => {
            "始终加密。此处、服务或 PGSSLROOTCERT 提供的根证书按 Verify CA 检查。没有根证书时不检查证书。"
        }

        // ODBC connection-string refusals (db/odbc_string.rs), shown in the form
        // and on open, through Refusal::translated.
        "A DSN keeps its server's address in odbc.ini, where DBDelve cannot route it through a tunnel. Write the connection string out to use one." => {
            "DSN 把服务器地址保存在 odbc.ini 中，DBDelve 无法通过隧道转发。要使用隧道，请直接写出连接字符串。"
        }
        "The connection string names no host (HOSTNAME, HOST or SERVER), so there is nothing for the tunnel to forward to." => {
            "连接字符串未指明主机（HOSTNAME、HOST 或 SERVER），隧道没有可转发的目标。"
        }
        "The connection string names its host more than once, and drivers disagree on which one wins, so DBDelve cannot tell where the tunnel should go." => {
            "连接字符串多次指明主机，而各驱动对以哪个为准说法不一，DBDelve 无法确定隧道应指向何处。"
        }
        "The connection string names its port more than once, so DBDelve cannot tell where the tunnel should go." => {
            "连接字符串多次指明端口，DBDelve 无法确定隧道应指向何处。"
        }
        "Name the port (PORT=…, or Server=host,port) so the tunnel knows where to forward." => {
            "请指明端口（PORT=…，或 Server=host,port），隧道才知道转发到哪里。"
        }
        "The host in the connection string is not one plain host name or address, which is all a tunnel can forward to." => {
            "连接字符串中的主机不是一个单纯的主机名或地址，而隧道只能转发到这样的地址。"
        }
        "The port in the connection string is not a number from 1 to 65535." => {
            "连接字符串中的端口不是 1 到 65535 之间的数字。"
        }
        "Name the driver once (DRIVER=…), since where a driver reads its port decides where the tunnel's port goes." => {
            "请只指明一次驱动（DRIVER=…），因为驱动从哪里读端口，隧道的端口就写在哪里。"
        }
        "DBDelve knows where the SQL Server, PostgreSQL, MySQL, MariaDB and Db2 drivers read their port, and not this DRIVER, so it cannot be sure the driver would dial the tunnel." => {
            "DBDelve 只知道 SQL Server、PostgreSQL、MySQL、MariaDB 和 Db2 驱动从哪里读取端口，而不认识这个 DRIVER，因此无法确定驱动会拨号到隧道。"
        }
        "Microsoft's SQL Server driver reads its port only after a comma in Server or Address (Server=host,port), so write it there." => {
            "微软的 SQL Server 驱动只在 Server 或 Address 的逗号之后读取端口（Server=host,port），请把端口写在那里。"
        }
        "This driver reads no port after a comma in its host, so write the port as PORT=…." => {
            "此驱动不在主机的逗号之后读取端口，请把端口写成 PORT=…。"
        }
        "The connection string has a { with no closing }." => "连接字符串有一个 { 没有对应的 }。",
        "The connection string has text after a closing } before the next ;." => {
            "连接字符串在一个 } 之后、下一个 ; 之前还有文本。"
        }
        "The connection string has an entry that is not key=value." => {
            "连接字符串有一项不是 key=value 的形式。"
        }
        "The connection string has an entry with no key before the =." => {
            "连接字符串有一项在 = 之前没有键名。"
        }
        "This connection string could not be routed through the tunnel." => {
            "此连接字符串无法通过隧道转发。"
        }
        "The connection string holds a control character, which drivers read differently, so DBDelve cannot be sure what it says." => {
            "连接字符串含有控制字符，各驱动对其解读不一，DBDelve 无法确定其含义。"
        }
        "The connection string has a braced value holding ;, = or }, or a { after a space, which drivers read differently, so DBDelve cannot be sure where the tunnel should go." => {
            "连接字符串有一个含 ;、= 或 } 的花括号值，或空格后跟 {，各驱动对其解读不一，DBDelve 无法确定隧道应指向何处。"
        }
        "This looks like a connection URL or another value that is not an ODBC connection string, and it could hold a password, which would be stored in plain text. Enter a DSN name or KEY=value pairs, and put the password in the Password field." => {
            "这看起来是一个连接 URL 或其他不是 ODBC 连接字符串的值，其中可能含有密码，会被明文保存。请输入 DSN 名称或 KEY=value 形式的键值对，并把密码填在“密码”字段中。"
        }
        "The connection string holds a password or another secret, which would be stored in plain text. Put the password in the Password field, which is kept in the Keychain." => {
            "连接字符串中含有密码或其他机密，会被明文保存。请把密码填在“密码”字段中，它保存在钥匙串里。"
        }

        // Session, review notes and explorer (session.rs, db/clickhouse/edit.rs,
        // db/target.rs, editing.rs).
        "Filter queries and objects…" => "筛选查询与对象…",
        "Query name" => "查询名称",
        "Filter columns and values…" => "筛选列与值…",
        "Search settings" => "搜索设置",
        "Folder name" => "文件夹名称",
        "e.g. NULL or \\N" => "如 NULL 或 \\N",
        "Ran one at a time: a transaction is open on this connection." => {
            "逐条运行：此连接上有一个事务尚未结束。"
        }
        "Ran one at a time: this connection's session settings were changed." => {
            "逐条运行：此连接的会话设置已被更改。"
        }
        "This result was interrupted. Run the statement again to see it." => {
            "此结果已被中断。重新运行该语句即可查看。"
        }
        "Apply edits" => "应用修改",
        "Delete row" => "删除行",
        "Runs as one transaction through the driver. Each statement must change exactly one row, or nothing is saved." => {
            "通过驱动作为一个事务运行。每条语句必须恰好修改一行，否则什么都不保存。"
        }
        "ClickHouse has no transaction. The statements run one at a time and stop at the first one refused or failed; the ones before it stay applied." => {
            "ClickHouse 没有事务。各语句逐条运行，遇到第一条被拒绝或失败的即停止；之前的语句保持已生效。"
        }
        "Each row is matched by all of its values. Just before each statement runs, DBDelve counts the rows that match and runs it only if exactly one does." => {
            "每一行按它的全部值匹配。每条语句运行前，DBDelve 会先数出匹配的行数，只在恰好一行时才运行。"
        }
        "This table cannot take a lightweight UPDATE, so the change is an ALTER TABLE ... UPDATE mutation. It rewrites the parts holding the row, which can be slow on a large table, and it returns once every replica has applied it." => {
            "此表不支持轻量 UPDATE，因此这次修改是一条 ALTER TABLE ... UPDATE 变更。它会重写保存该行的数据块，在大表上可能很慢，并且要等每个副本都应用完才返回。"
        }
        "A table with projections deletes rows only when lightweight_mutation_projection_mode is not throw; DBDelve refuses the delete before it runs otherwise." => {
            "带 projections 的表只有在 lightweight_mutation_projection_mode 不为 throw 时才能删行；否则 DBDelve 会在运行前拒绝这次删除。"
        }
        "Values go to the server as quoted text and it converts each to its column's type. A Variant or Dynamic value is stored as a String. A FixedString holding a NUL byte, a Nested column's dotted parts and an AggregateFunction state cannot be written, and a Map cannot be edited, only inserted." => {
            "值以带引号的文本发给服务器，由它转换成各列的类型。Variant 或 Dynamic 值会存为 String。含 NUL 字节的 FixedString、Nested 列的点分字段和 AggregateFunction 状态无法写入，Map 无法编辑、只能插入。"
        }

        // Dialogs and explorer menus (workspace/forms.rs, exports.rs, explorer.rs).
        "Choose the project they join." => "请选择这些连接归属的项目。",
        "Import" => "导入",
        "Checking…" => "正在检查…",
        "No rows reference this key." => "没有行引用此键。",
        "This tab has cell edits that have not been applied. Closing it discards them." => {
            "此标签页有尚未应用的单元格修改。关闭标签页会丢弃这些修改。"
        }
        "Discard" => "丢弃",
        "This cannot be undone." => "此操作无法撤销。",
        "Mode" => "模式",
        "Switch to" => "切换到",
        "and run" => "并运行",
        "Confirm" => "确认",
        "Run once" => "运行一次",
        "dbdelve can't parse this, so it can't tell what it does or whether this connection's mode covers it." => {
            "dbdelve 无法解析这条语句，因此无法判断它做什么、以及当前连接的模式是否允许它。"
        }
        "Run stopped" => "运行已停止",
        "Stop leaves the results so far on screen and sends none of the rest. Continue sends the statement after the one that failed." => {
            "“停止”会把已出的结果留在屏幕上，不再发送其余语句。“继续”会发送失败那条之后的语句。"
        }
        "Stop" => "停止",
        "Continue" => "继续",
        "Edit rows restored from your last session?" => "编辑从上次会话恢复的行？",
        "Refresh with this query?" => "用这条查询刷新？",
        "Refresh runs:" => "刷新将运行：",
        "Don't ask again for this connection" => "此连接不再询问",
        "Refresh" => "刷新",
        "Edit anyway" => "仍要编辑",
        "Export All Rows runs this statement again, without the row limit, on a connection of its own, and writes each row as it arrives." => {
            "“导出全部行”会在一条独立的连接上不带行数上限地重新运行这条语句，并逐行写出每一行。"
        }
        "All rows cannot be exported: " => "无法导出全部行：",
        "Export All Rows" => "导出全部行",
        "Export" => "导出",
        "Delete?" => "删除？",
        "Delete project (its connections are kept)" => "删除项目（其中的连接会保留）",
        "Refresh schema" => "刷新结构",
        "No database objects found." => "没有找到数据库对象。",
        "Set as Active Schema" => "设为当前模式",
        "Open Data" => "打开数据",
        "Open Structure" => "打开结构",
        "Expand all schemas" => "展开全部模式",
        "Collapse all schemas" => "折叠全部模式",
        "Rename…" => "重命名…",
        "Delete…" => "删除…",
        "New Folder…" => "新建文件夹…",
        "Add to Folder" => "添加到文件夹",
        "The database is not known yet." => "尚未获知数据库。",
        "Pin" => "固定",
        "Unpin" => "取消固定",
        "Remove from Folder" => "从文件夹移除",
        "Copy DDL" => "复制 DDL",
        "Copy SELECT (Top 100)" => "复制 SELECT（前 100 行）",
        "Copy DROP" => "复制 DROP",
        "Copy TRUNCATE" => "复制 TRUNCATE",
        "Testing connection…" => "正在测试连接…",
        "Connection succeeded." => "连接成功。",

        // Import dialogs (import_dialog.rs, import_rows.rs).
        "Change file…" => "更换文件…",
        "Rows of this file are already in the table, and importing it again would add them twice. Change the file to import the rest." => {
            "此文件的行已在表中，再次导入会把它们添加两遍。更换文件以导入其余部分。"
        }
        "Checking the file…" => "正在检查文件…",
        "No problems found" => "未发现问题",
        "Unmapped table columns" => "未映射的表列",
        "The clipboard holds no rows to import." => "剪贴板里没有可导入的行。",
        "Open a table to import rows into." => "请先打开一个要导入行的表。",
        "This view takes no imported rows." => "此视图不接受导入的行。",
        "The connection is not open." => "连接未打开。",

        // Notices and refusals across the workspace (editing.rs, objects.rs,
        // queries.rs, profiles.rs, commands.rs, files.rs, exports.rs, tabs.rs).
        "Switch to Data to add a row." => "请切换到“数据”再添加行。",
        "This view takes no inserts." => "此视图不接受插入。",
        "These rows take no new row." => "这些行不接受新行。",
        "This column cannot be edited." => "此列不可编辑。",
        "Close the new row form before deleting a row." => "请先关闭新行表单再删除行。",
        "Deleting a row is offered on a table's rows, not on a query's results." => {
            "删除行只在表的行上提供，不适用于查询结果。"
        }
        "There is no read for this row's type." => "此行的类型没有对应的读取方式。",
        "The server fills every column here." => "这里的每一列都由服务器填充。",
        "Could not read the DDL: " => "无法读取 DDL：",
        "A row limit is a whole number above zero." => "行数上限必须是大于零的整数。",
        "Saved query." => "已保存查询。",
        "The rows on screen have no column " => "屏幕上的行没有列 ",
        "The schemas are still loading." => "模式仍在加载中。",
        "The catalog did not load, so there are no schemas to pick from." => {
            "结构目录没有加载，因此没有可选的模式。"
        }
        "A query tab has cell edits that have not been applied" => {
            "某个查询标签页有未应用的单元格修改"
        }
        "dbdelve can't parse the statement, so it can't tell that it only reads." => {
            "dbdelve 无法解析这条语句，因此无法确认它只读。"
        }
        "the statement writes, and running it again would write again." => {
            "该语句有写入，再次运行会再写一遍。"
        }
        "the statement reads or changes what only its own session holds." => {
            "该语句读取或更改的只有它自己的会话才持有。"
        }
        "more than one statement ran together to produce these rows." => {
            "这些行是多条语句一起运行产生的。"
        }
        "this connection's mode would stop the statement." => "此连接的模式会阻止这条语句。",
        "this connection has a transaction open or changed session settings, which a connection of its own would not see." => {
            "此连接上有打开的事务或已更改的会话设置，而独立连接看不到这些。"
        }
        "an export of every row is already running on this connection." => {
            "此连接上已有一次导出全部行正在运行。"
        }
        "the connection is not open." => "连接未打开。",
        "All rows were not exported: " => "全部行未能导出：",
        "Could not write" => "无法写入",
        "Open a connection to open a SQL file in." => "请打开一个连接来打开 SQL 文件。",
        "The SQL files were not opened: another connection came to the front while they were read." => {
            "SQL 文件未打开：读取它们时有另一个连接切换到了前台。"
        }
        "A SQL file opens only on a connection that runs SQL." => {
            "SQL 文件只能在运行 SQL 的连接上打开。"
        }

        // Status bar and titlebar chrome (workspace/mod.rs, import_dialog.rs,
        // views.rs, palette.rs, profiles.rs).
        "Cancelling count…" => "正在取消计数…",
        "Counting rows…" => "正在统计行数…",
        "Count" => "计数",
        "From Clipboard" => "从剪贴板",
        "From File…" => "从文件…",
        "Copy CREATE" => "复制 CREATE",
        "Copy INSERT" => "复制 INSERT",
        "Previous edit" => "上一处修改",
        "Next edit" => "下一处修改",
        "Reset silenced confirmations" => "重置已静默的确认",
        "Download" => "下载",
        "Update it with your package manager," => "请用你的软件包管理器更新，",
        "or download it from GitHub." => "或从 GitHub 下载。",
        "Choose an existing project" => "选择一个已有项目",
        "Commit as it goes" => "边导边提交",
        "Parse as" => "解析为",
        "Actions" => "操作",

        // Enum labels used across the UI (sql.rs, structure_grid.rs, export.rs,
        // export/clipboard.rs, tls.rs, theme/mod.rs). "Read-write", "Full",
        // "Columns", "Dark theme" and "Light theme" are already in the
        // palette and settings sections above.
        "DELETE without WHERE" => "不带 WHERE 的 DELETE",
        "Indexes" => "索引",
        "Constraints" => "约束",
        "Foreign keys" => "外键",
        "Text" => "文本",
        "CSV with Header" => "CSV（含表头）",
        "INSERT SQL" => "INSERT SQL",
        "Unicode Table" => "Unicode 表格",
        "ASCII Table" => "ASCII 表格",
        "Disable" => "禁用",
        "Prefer" => "优先",
        "Require" => "要求",
        "Verify CA" => "验证 CA",
        "Verify Full" => "完整验证",
        "Gray" => "灰",
        "Red" => "红",
        "Orange" => "橙",
        "Yellow" => "黄",
        "Green" => "绿",
        "Blue" => "蓝",
        "Purple" => "紫",
        "Edit connection" => "编辑连接",
        "New connection" => "新建连接",
        "Save" => "保存",
        "Connect" => "连接",
        "Test" => "测试",
        "Change engine" => "切换引擎",
        "Security" => "安全",
        "Behaviour" => "行为",
        "Encryption" => "加密",
        "Access" => "访问级别",
        "Color" => "颜色",
        "Run as" => "以…运行",
        "Choose a file" => "选择文件",
        "The host is a DNS name whose records list the servers (mongodb+srv)." => {
            "该主机是一个 DNS 名称，其记录列出各台服务器（mongodb+srv）。"
        }
        "How DBDelve writes SQL for this connection: quoting, paging and the Read-only hold." => {
            "DBDelve 为此连接书写 SQL 的方式：标识符引用、分页以及只读保持。"
        }
        "Host and port are as the SSH host sees them: localhost is the SSH host itself." => {
            "主机与端口以 SSH 主机的视角为准：localhost 即 SSH 主机本身。"
        }
        "Host and port are as the SSH host sees them: localhost is the SSH host itself. A Host such as /var/run/postgresql is its Unix socket directory; Run as is the OS user sudo opens the socket as, for peer authentication." => {
            "主机与端口以 SSH 主机的视角为准：localhost 即 SSH 主机本身。形如 /var/run/postgresql 的主机是它的 Unix 套接字目录；“以…运行”是 sudo 打开套接字所用的操作系统用户，用于对等身份验证。"
        }
        "Duplicate" => "复制",
        "to a project…" => "到某个项目…",
        "New connection in" => "新建连接于",
        "Rename" => "重命名",
        "Delete" => "删除",
        "New connection…" => "新建连接…",
        "New project…" => "新建项目…",
        "Disconnect from" => "断开",
        "Scratch query" => "草稿查询",
        "empty" => "空",
        "Succeeded" => "成功",
        "Failed" => "失败",
        "1 connection" => "1 条连接",
        "connections" => "条连接",

        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_id_round_trips_and_an_unknown_one_reads_as_none() {
        for language in Language::ALL {
            assert_eq!(
                Language::from_stored_id(language.stored_id()),
                Some(language)
            );
        }
        assert_eq!(Language::from_stored_id("fr"), None);
    }

    #[test]
    fn an_untranslated_string_comes_back_unchanged() {
        set_language(Language::SimplifiedChinese);
        assert_eq!(tr("no such chrome string"), "no such chrome string");
        set_language(Language::English);
        assert_eq!(tr("Quit dbdelve"), "Quit dbdelve");
    }
}
