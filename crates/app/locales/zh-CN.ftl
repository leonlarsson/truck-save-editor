# Simplified Chinese.
#
# Truck Save Editor 的简体中文文本。
#
# Fluent 格式：https://projectfluent.org/fluent/guide/
# 一个概念，一个词：这里用某个词表示某样东西，就处处都用同一个词。游戏里有的词，用游戏自己的说法。
# 中文没有复数形式：$count 直接写进句子；金额传进来时已经格式化好了。
# en.ftl 里的每条消息这里都有，变量也相同（有测试检查）。

## Start screen

start-choose = 选择要编辑的存档
start-looking = 正在查找你的存档…
start-none-title = 没有找到存档
start-none-body = 下面这些位置都没有游戏档案。如果你在这台电脑上玩，请启动游戏并保存一次：回到这个窗口时列表会自动更新。如果你的存档在别处，比如备份或另一个硬盘，请添加那个文件夹。
start-look-again = 重新查找
start-your-saves = 你的存档
start-game-saves = 游戏保存的存档
start-game-saves-hint = 自动存档和快速存档。游戏会在你玩的时候替换它们。
start-game-saves-more = 再显示 { $count } 个
start-game-saves-fewer = 收起
start-showing-cloud = “{ $name }”中有 { $count } 个存档，保存在 Steam 云中，所以在你玩游戏的每台电脑上都一样。
start-showing-local = “{ $name }”中有 { $count } 个存档，只保存在这台电脑上。
start-profile-empty-title = “{ $name }”中还没有存档
start-profile-empty-body = 在游戏中保存一次，它就会显示在这里。回到这个窗口时列表会自动更新。
start-folders = 查找存档的位置
start-folders-description = 游戏会把每个档案保存在 Steam 云或这台电脑上，取决于该档案在游戏中的设置。
start-folders-missing = 还查找了 { $count } 个不在这台电脑上的文件夹
start-folders-missing-hide = 隐藏不存在的文件夹
start-folder-added = 由你添加
start-folder-profiles = { $count } 个档案
start-folder-empty = 没有档案
start-folder-missing = 不存在
start-folder-no-steam = 这台电脑上没有找到 Steam
start-folder-show = 打开文件夹
start-folder-remove = 不再查找这里
start-folder-add = 添加文件夹…
start-folder-drop = 也可以把存档或档案文件夹拖到这个窗口上。
start-folder-choose = 选择包含存档的文件夹
start-folder-not-saves = { $path } 中没有存档或档案。请选择游戏的 profiles 文件夹、某个档案的文件夹，或某个存档的文件夹。
start-slot-missing = 需要 { $count } 个未安装的 DLC 或模组
start-slot-number = 存档 { $number }
start-slot-search = 按名称或存档序号搜索
start-profile = 档案
start-profile-search = 搜索档案…
profile-place = { $name } · { $place }
profile-game-place = { $name } · { $game } · { $place }
start-game-detail = { $profiles } 个档案 · { $saves } 个存档
start-game-none = 这台电脑上没有找到
location-steam-cloud = Steam 云
location-this-pc = 这台电脑
location-loose = 单独的存档

## Lists

list-separator = 、

## Save slot names (for saves without a name of their own)

slot-unnamed = 未命名存档
slot-autosave = 自动存档
slot-autosave-drive = 驾驶中自动存档
slot-autosave-job = 接任务时自动存档
slot-quicksave = 快速存档
slot-multiplayer-backup = 联运前

## How long ago

time-just-now = 刚刚
time-minutes-ago = { $count } 分钟前
time-hours-ago = { $count } 小时前
time-days-ago = { $count } 天前
time-weeks-ago = { $count } 周前
time-months-ago = { $count } 个月前
time-years-ago = { $count } 年前

## Sidebar and pages

sidebar-new = 新
sidebar-career = 生涯
sidebar-company = 公司
sidebar-map = 地图
sidebar-advanced = 高级
page-overview = 概览
page-fleet = 车队
page-garages = 车库
headquarters = 总部
headquarters-pick = 选择城市
page-drivers = 驾驶员
page-map = 地图
page-cities = 城市
page-world-map = 世界地图
page-gallery = 画廊
page-all-data = 全部数据
switch-save = 切换存档

## Header

header-subtitle = { $game } · { $place }
changes-count = { $count ->
    [0] 没有更改
   *[other] { $count } 项更改
}
discard = 放弃
save = 保存
save-open = 保存…
details-open = 详情…
settings-open = 设置…
game-settings-open = 游戏设置…
saving = 正在保存…

## Opening, closing and saving

opening = 正在打开“{ $name }”…
open-failed = 无法打开“{ $name }”
close-unsaved-title = 不保存就关闭“{ $name }”？
close-unsaved-body = 你的 { $count } 项更改将会丢失。
close-unsaved-confirm = 不保存并关闭
quit-unsaved-title = 不保存“{ $name }”就退出？
quit-unsaved-confirm = 不保存并退出
save-confirm-title = 保存对“{ $name }”的更改？
cancel = 取消
save-as-new-slot = 另存为新存档
save-as-new-slot-tooltip = 把更改写入一个新的存档，这个存档保持不变。
save-as-new-slot-loose = 这个存档是单独的，不在任何档案里，所以没有可以添加存档的档案。
save-as-new-slot-running = 请先关闭游戏：新存档可能不会出现在正在运行的游戏的列表中。
new-slot-name = { $name }（已编辑）
saved-as-new-title = 已保存并检查为“{ $name }”
saved-as-new-body = “{ $original }”没有改变。你现在编辑的是新的存档。
save-confirm-note = 会先备份这个存档，写入后还会重新读取并检查存档。
save-confirm-running = 游戏正在运行。保存后，请从游戏菜单中载入这个存档（如果先在游戏中覆盖它，更改就会丢失）。载入后如果还想再次修改，请先在游戏中覆盖这个存档，然后在这里重新打开它。
save-running-game-slot = 游戏正在运行，而这个存档是游戏在你游玩时自己写入的。关闭游戏后才能保存到这里，或者使用“覆盖另一个存档…”，把更改保存到你自己的某个存档中。
save-running-profile = 游戏正在运行，而其中一些更改属于档案（例如公司名称），游戏退出时会写入档案。关闭游戏后才能保存这些更改。
save-running-cloud = 游戏正在运行，而这个档案在 Steam 云中：游戏通过 Steam 读取存档，重启后才能看到更改。关闭游戏后再保存。
save-running-loaded = 游戏在上次保存这个存档之后已经载入过它，并会一直使用那份副本，直到覆盖它或重启游戏，所以看不到这些更改。请先在游戏中覆盖这个存档，然后在这里重新打开它，再进行更改。
save-changed-on-disk = 这个存档在你打开之后已经改变：游戏覆盖了它。保存这些更改会丢掉游戏的那次保存。请重新打开它，然后在那里进行更改。
save-over-slot-games-own = 由游戏自己写入
save-over-slot-loaded = 已在游戏中载入：请先在游戏中覆盖它
save-confirm-cloud = 这个档案在 Steam 云中：如果 Steam 问你保留哪个副本，请选择这台电脑上的那个。“另存为新存档”不可用，因为游戏只列出它自己创建的存档；如果想保留这个存档不变，请改为覆盖另一个存档。
save-prepare-failed = 无法准备存档
save-no-backup-folder-title = 无法保存
save-no-backup-folder = 没有可以存放备份的文件夹，所以什么都没有写入。
save-over-other = 覆盖另一个存档…
save-over-other-tooltip = 把更改写入这个档案的另一个存档，这个存档保持不变。支持 Steam 云。
save-over-pick-title = 覆盖保存哪个存档？
save-over-pick-body = 你选择的存档会先被备份，然后被带有你的更改的“{ $original }”替换。它的名称保持不变。“{ $original }”本身保持不变。
save-over-confirm-title = 替换“{ $name }”？
save-over-confirm-body = 会先备份“{ $name }”，然后用带有你的更改的“{ $original }”替换它，名称仍为它自己的。“{ $original }”保持不变，之后你继续编辑“{ $name }”。
save-over-confirm = 替换
save-over-no-backups = 没有地方存放备份，所以什么都没有写入。
saved-over-title = 已覆盖保存“{ $name }”并检查
saved-over-body = “{ $original }”没有改变。你现在编辑的是另一个存档。
duplicate-tooltip = 复制…
duplicate-cloud = 在 Steam 云上，游戏只列出它自己写入的存档，所以在这里复制的副本不会显示在游戏中。请在游戏中保存到新的存档，或把整个档案复制为本地档案（档案工具）。
duplicate-loose = 单独的存档没有档案可以放副本。
duplicate-title = 复制“{ $name }”？
duplicate-body = 副本“{ $copy }”会放在档案的一个新存档中。“{ $name }”保持不变。
duplicate-confirm = 复制
duplicate-name = { $name }（副本）
duplicated-title = 已复制为“{ $name }”
duplicated-body = “{ $original }”没有改变。
duplicate-failed = 无法复制“{ $name }”
saved-title = 已保存并检查“{ $name }”
saved-backup = 之前的版本在备份中。
save-failed = 无法保存“{ $name }”
save-profile-failed = 存档已写入，但公司名称没能写入：它仍在等待保存

## Warnings

newer-game-warning = 这个存档来自比本编辑器测试过的更新的游戏版本。编辑器不理解的内容都会原样保留，但请在游戏中检查你的更改，并保留好备份。

## Undo and redo

undo = 撤销
redo = 重做
save-tooltip = 查看更改并保存 (Ctrl+S)
undo-tooltip = 撤销 (Ctrl+Z)
redo-tooltip = 重做 (Ctrl+Shift+Z)

## Jobs

page-jobs = 任务
jobs-summary = { $count ->
    [one] 1 个可接任务
   *[other] { $amount } 个可接任务
}
jobs-offers = 可接任务
jobs-keep = 让每个任务保留一周
jobs-keep-tooltip = 让每个可接任务至少保留一周游戏时间，这样你想要的任务就不会消失。
jobs-kept-week = 至少保留一周
jobs-table = 可接任务
jobs-search = 按城市、公司或货物搜索
jobs-filter-my-garages = 来自我的车库
jobs-filter-urgent = 特快
jobs-filter-no-ferry = 不坐渡轮
column-from = 始发地
column-to = 目的地
column-cargo = 货物
column-distance = 距离
column-expires = 截止时间
column-urgency = 紧急程度
job-place = { $company }，{ $city }
job-urgency-standard = 标准
job-urgency-important = 普快
job-urgency-urgent = 特快
new-job-open = 创建任务…
new-job-title = 创建任务
new-job-description = 保存时在货运市场上放一个任务：从运出这种货物的公司运到接收它的公司，使用游戏中已经用来运这种货物的挂车。
new-job-from = 始发地
new-job-cargo = 货物
new-job-to = 目的地
new-job-trailer-label = 挂车
new-job-pick = 选择…
new-job-company = { $company }，{ $city }
new-job-cargo-on = { $cargo } · { $body }
new-job-trailer = { $body }，{ $chassis } · { $count } 个单位
new-job-add = 添加任务
new-job-added = 保存时任务会出现在市场上
new-job-incomplete = 选择始发地、货物、目的地和挂车。
new-job-no-route = 这两座城市之间没有可以借用距离的任务，而且地图还没有读取。
new-job = 新任务
new-job-before = 无
new-job-after = { $cargo }，{ $from } → { $to }
job-expires-in = { $minutes } 分钟后
job-expires-in-hours = { $hours } 小时后
job-expires-in-days = { $days } 天后
job-expired = 已过期
job-ferry = { $distance } · 渡轮

## Detail panels

detail-truck = 卡车
detail-coach = 客车
detail-trailer = 挂车
detail-driver = 驾驶员
detail-garage-in = { $city } 的车库
detail-about = 基本信息
detail-gone = 存档中已经没有这一项了。
part-engine = 发动机
part-transmission = 变速器
part-cabin = 驾驶室
part-chassis = 底盘
part-body = 车身
part-wheels = 车轮
repair-all-parts = 全部修理
fill-tank = 加满油箱
driver-from = 来自{ $city }
driver-now-in = 现在在{ $city }
driver-max = 将这名驾驶员的技能升满
garage-empty = 无
garage-make-large = 升级为大型车库
garage-buy-large = 购买大型车库

## Filters

filter-count = { $shown } / { $total }
filter-no-matches = 没有匹配项
filter-no-matches-body = 试试别的搜索词，或清除筛选。
drivers-none = 还没有驾驶员
drivers-none-body = 在这里添加驾驶员，或在游戏中的司机介绍所雇用。
jobs-none = 没有可接任务
jobs-none-body = 游戏会在你驾驶时填充任务市场；这个存档还没有任务。
filter-clear = 清除筛选
fleet-search = 按型号、车牌或车库搜索
fleet-filter-worn = 需要修理
fleet-filter-no-garage = 无车库
fleet-filter-yours = 你的
fleet-yours = 你的
garages-search = 按城市搜索
garages-filter-owned = 已拥有
garages-filter-not-large = 非大型
drivers-search = 按城市搜索
drivers-filter-not-maxed = 未升满
map-search = 按城市搜索
map-filter-not-visited = 未到访
map-filter-dealer-locked = 未发现经销商
map-filter-recruitment-locked = 未发现司机介绍所

## Quick start

quick-start = 快速开局
quick-start-open = 快速开局…
quick-start-description = 新生涯常用的更改，一次搞定。在游戏中新建一个档案，在这里打开它的存档，然后选择你想要的。一次撤销就能全部撤回，保存之前什么都不会写入。
quick-start-rich = 富裕开局
quick-start-everything = 全部解锁
quick-start-money = 设置资金
quick-start-hq-garage = 在{ $city } 拥有一座大型车库
quick-start-apply = 应用
quick-start-no-coaches = 这个存档没有客车生涯（客车 DLC）。
quick-start-no-hq = 这个存档还没有总部城市。
quick-start-hq-large = 你的总部车库已经是大型车库了。
quick-start-needs-game = 需要这台电脑上安装了游戏：游戏数据会说明哪些城市有它们。
quick-start-online-dealer = 解锁在线购买卡车
quick-start-online-dealer-open = 你已经可以在线购买卡车了。
quick-start-online-dealer-needs-dealer = 需要先发现一家卡车经销商：请同时勾选“发现所有经销商”。

## Settings

page-settings = 设置
page-game-settings = 游戏设置
settings-language = 语言
settings-language-description = 编辑器的语言。如果游戏有这种语言的文本，游戏里的名称（城市、货物、等级）也会随之切换。
settings-appearance = 外观
settings-appearance-system = 跟随系统
theme = 主题
theme-edit = 编辑主题…
theme-edit-palette = 编辑主题
settings-appearance-description = 编辑器的主题：始终用同一个，或者系统为浅色时用一个、为深色时用另一个。修改主题的颜色后，它就成了你自己的主题；主题也可以以文本形式分享。
settings-theme-for-light = 系统为浅色时
settings-theme-for-dark = 系统为深色时
theme-builtin-light = 浅色
theme-builtin-dark = 深色
theme-old-steam = 旧版 Steam
theme-xp = XP
theme-retro = 复古
theme-retro-light = 复古浅色
theme-night-cab = 夜间驾驶室
theme-copy-name = { $theme }（自定义）
theme-pasted-name = 粘贴的主题
theme-description = 这里显示主题的每一种颜色。修改会立即生效。
theme-built-in = 内置主题。修改任意颜色都会生成一份属于你自己的副本。
theme-unofficial = 仿照某款旧应用风格的非官方外观，并非其开发者制作或认可。
theme-name = 名称
theme-copy-tooltip = 把当前主题复制为一行文本，方便分享。
theme-paste-tooltip = 从剪贴板添加一个以文本形式分享的主题到你的主题中。
theme-added = 已添加主题：{ $theme }
theme-delete = 删除主题…
theme-delete-built-in = 内置主题无法删除。
theme-delete-confirm-title = 删除“{ $theme }”？
theme-delete-confirm-description = 它的颜色将永久丢失：想保留就先复制它。用到它的地方会改为显示 { $based_on }。
theme-delete-confirm = 删除
theme-search = 搜索颜色
theme-changed = 已更改
theme-colour-changed = { $colour } · 已更改
theme-reset-colour = 重置
theme-copy = 复制主题
theme-copied = 主题已复制
theme-paste = 粘贴主题
theme-not-a-theme = 剪贴板里没有主题。先用“复制主题”复制一个，再粘贴到这里。
theme-group-shape = 形状和尺寸
theme-shape-radius = 圆角
theme-shape-radius-large = 对话框和通知的圆角
theme-shape-size = 文字和间距大小
theme-shape-shadows = 按钮和输入框下的阴影
theme-shape-bevels = 按钮和输入框的斜面
theme-colour-gradient = 渐变 { $from } → { $to }
theme-gradient = 渐变
theme-gradient-to = 渐变至
theme-gradient-to-colour = { $colour } 渐变到的颜色
theme-gradient-down = 从上到下
theme-gradient-across = 从左到右
theme-bevel-light = 亮边
theme-bevel-dark = 暗边
theme-shape-pixels = { $value } px
theme-group-general = 常规
theme-group-accents = 强调色
theme-group-status = 状态
theme-group-buttons = 按钮
theme-group-lists = 列表和表格
theme-group-navigation = 侧边栏和标签页
theme-group-controls = 控件和图表
theme-group-palette = 调色板
theme-group-other = 其他
settings-game = 游戏文件夹
settings-game-description = { $game } 的安装位置。编辑器从这里读取等级表、名称和图标，绝不会修改其中的任何内容。
settings-game-found = 已自动找到
settings-game-picked = 由你选择
settings-game-not-found = 未找到。请选择游戏的安装文件夹。
settings-game-not-game = 这个文件夹里没有游戏：找不到 def.scs。
settings-game-choose = 选择文件夹…
settings-game-automatic = 自动查找
settings-backups = 备份
settings-backups-description = 每次保存存档时都会备份，备份存放在这里，位于游戏文件夹之外。
settings-backups-open = 打开文件夹
settings-backups-change = 选择文件夹…
settings-backups-change-tooltip = 把备份存放到其他文件夹，例如另一个磁盘上的文件夹。
settings-backups-choose = 选择存放备份的文件夹
settings-backups-default = 使用默认文件夹
settings-backups-default-tooltip = 重新把备份存放在 { $folder }。
settings-backups-inside-saves = 这个文件夹位于 { $folder } 中，游戏把存档放在那里。备份放在那里可能会被 Steam 云上传，或被游戏当成档案：请选择它之外的文件夹。
settings-backups-not-writable = 编辑器无法在这个文件夹中写入。请另选一个。
settings-backups-moving = 正在移动备份…
backups-move-title = 把备份移到新文件夹？
backups-move-body = 目前的备份在 { $folder }。可以一起移过去，也可以留在原处：留下的备份不会显示在“备份”中，除非再次选择那个文件夹。
backups-move = 移动备份
backups-leave = 留在原处
backups-moved = 备份已移到 { $folder }
backups-move-failed = 无法移动备份：所有备份仍在 { $folder }，新的备份也仍会放在那里
game-settings = 游戏内
game-settings-description = 游戏本身的设置，保存在它的 config.cfg 中。每次修改前都会先备份这个文件。
game-settings-console = 开发者控制台（在游戏中按 ~ 打开）
game-settings-convoy = 联运最多 { $count } 人
game-settings-running = 请先关闭游戏再修改这些设置：游戏退出时会写入自己的设置。
game-settings-none = 找不到游戏的设置文件。请先启动一次游戏，然后再回来。
game-settings-failed = 无法修改游戏设置：{ $error }
settings-updates = 更新
settings-updates-description = 编辑器可以向 GitHub 查询是否有新版本。只有这时候才会联网，不会发送任何关于你或你的存档的信息。更新就是下载新版本并替换 .exe；你的设置和备份都会保留。
updates-not-checked = 尚未检查。
updates-checking = 正在检查…
updates-up-to-date = 你使用的是最新版本（{ $version }）。
updates-available = 版本 { $version } 已发布。
updates-download = 下载…
updates-failed = 无法连接 GitHub。请检查网络连接后重试。
updates-check-now = 立即检查
updates-check-on-start = 编辑器启动时检查
updates-banner = 版本 { $version } 已发布
updates-sidebar = 更新到 { $version }…
update-dialog-body = 你当前的版本是 { $current }。点击“下载”会打开 GitHub，你可以在那里获取新版本。
update-skip = 跳过此版本
update-later = 稍后提醒
settings-live-log = 实时日志
settings-live-log-description = 用于报告实时功能的问题。日志只记录时间，不包含你的存档内容。
settings-live-log-on = 写入实时日志
settings-live-log-open = 打开文件夹
settings-reset = 重置编辑器
settings-reset-description = 把编辑器的设置恢复到第一次使用时的样子：语言、主题、游戏文件夹、在开始界面添加的文件夹，以及检查更新。你的主题、存档和备份保持不变。
settings-reset-button = 重置设置…
settings-reset-confirm-title = 重置编辑器的设置？
settings-reset-confirm = 重置
settings-reset-themes-button = 重置设置和主题…
settings-reset-themes-none = 你没有可删除的自定义主题。
settings-reset-themes-confirm-title = 重置编辑器的设置并删除你的 { $count } 个主题？
settings-reset-themes-description = 把编辑器的设置恢复到第一次使用时的样子，并永久删除你创建或粘贴的 { $count } 个主题：想保留的请先复制。你的存档和备份保持不变。
settings-reset-themes-confirm = 重置并删除
settings-about = 关于
settings-version = 版本 { $version }
settings-source = GitHub 上的源代码
licences-open = 开源许可证
licences-title = 开源许可证
licences-description = 编辑器使用了其他项目的代码，遵循它们各自的许可证。先列出为它改编的代码，再列出编辑器内的每个库及其许可证（打开即可阅读）。
settings-not-affiliated = 与 SCS Software 无关联，也未获其认可。

## Command palette

palette-open = 命令…
palette-shortcut = Ctrl+K
settings-shortcut = Ctrl+,
palette-placeholder = 输入命令或页面…
palette-group-pages = 前往
palette-group-actions = 操作
palette-group-app = 存档和应用
palette-go = { $page }
palette-max-truck-skills = 所有卡车技能升满
palette-max-coach-skills = 所有客车技能升满
palette-all-adr = { $game ->
   *[other] 所有危险货物类别
}
palette-repair-trucks = 修理所有卡车
palette-repair-coaches = 修理所有客车
palette-repair-trailers = 修理所有挂车
palette-refuel-all = 加满所有油箱
palette-save = 保存…
palette-buy-all-garages = 买下所有车库，全部大型
palette-upgrade-owned-garages = 把已拥有的车库升级为大型
palette-discard = 放弃更改
palette-theme = 切换浅色或深色模式
report-problem = 报告问题…
support = 支持作者
support-tip = 喜欢本编辑器吗？可以在 Buy Me a Coffee 上打赏。将在浏览器中打开。
thanks-title = 喜欢本编辑器吗？
thanks-body = { $app } 是免费的。如果它对你有帮助，可以给作者打赏。只会询问这一次。
thanks-close = 不用了
report-this = 报告此问题
report-description = 在浏览器中打开 GitHub 上的新问题，已填好编辑器的版本。在你发布之前，什么都不会发送。
crash-title = 编辑器上次意外关闭
crash-body = 出了点问题，编辑器不得不停止运行。你的存档没有受到影响：不先备份就不会写入任何内容。报告它会打开一个 GitHub 问题，写明发生了什么，由你检查后发布。
crash-dismiss = 关闭
palette-live-settings = 实时设置
palette-save-as-text = 以文本显示存档
palette-report = 在 GitHub 上报告问题

## Backups

backups = 备份
backups-intro = 每次保存时都会备份存档，备份存放在游戏文件夹之外。恢复备份前会先备份当前的内容，所以恢复也可以撤回。
backups-none = 还没有备份
backups-none-body = 第一次保存这个存档时会创建备份。
backup-made-at = 创建于 { $time }（UTC）
backup-show = 在文件夹中显示
backup-restore = 恢复
restore-title = 从这个备份恢复“{ $name }”？
restore-body = { $changes ->
    [0] 存档当前的内容会先备份。
   *[other] 存档当前的内容会先备份。你未保存的 { $changes } 项更改将会丢失。
}
restored-title = 已恢复“{ $name }”
restored-body = 存档已重新打开，内容与备份时一致。
restore-failed = 无法恢复“{ $name }”

## Overview

amount-hint = 试试 2.5M、10K、+1M 或 -500K。
company-section = 你的公司
profile-name = 档案名称
company-name = 公司名称
company-name-description = 你的公司名称和档案名称，作用于整个档案和其中的每个存档。它们保存在档案文件中，写入前会先备份该文件。
money = 资金
money-description = 你公司的银行余额。
money-label = 银行余额
experience = 卡车经验
experience-description = 你作为卡车司机的等级。
experience-label = 卡车经验值
coach-experience = 客车经验
coach-experience-description = 客车模式的等级是独立的。
coach-experience-label = 客车经验值
experience-unit = XP
experience-amount = { $amount } XP
skills = 卡车技能
level-number = 等级 { $level }
level-progress = 等级 { $next } 进度 { $percent }%
level-progress-label = 升至下一等级的进度
level-step = { $count } 级
coach-skills = 客车技能
coach-skills-description = 每项客车技能最高 3 级。
coach-services = 客车服务
coach-services-description = 游戏统计数据中显示的你的客车生涯。游戏根据记录的服务计算这些数据，所以乘客会分摊到各次服务中。
coach-service-count = 服务次数
coach-passengers = 已运送乘客
coach-average-satisfaction = 平均满意度
coach-best-satisfaction = 最高满意度
coach-distance = 客车里程
coach-stops = 已发现的公交站
coach-stops-found = { $found }/{ $count }
coach-perfect-satisfaction = 满意度全满
coach-perfect-satisfaction-tooltip = 每次记录的服务中乘客都完全满意离开，因此平均和最高满意度都变为 100%。
coach-discover-stops = 发现所有公交站
coach-discover-stops-tooltip = 把地图上的每个公交站都标记为已发现，就像你都去过一样。
coach-skill-longer-duties = 延长班次
coach-skill-longer-duties-description = 每个班次的站点更多
coach-skill-demanding-timetables = 高要求时刻表
coach-skill-demanding-timetables-description = 时刻表更严格，经验奖励更多
coach-skill-premium-service = 优质服务
coach-skill-premium-service-description = 乘客付得更多，也更不宽容
coach-skill-cushioned-journey = 行程平稳
coach-skill-cushioned-journey-description = 平稳驾驶收入更高、收获更多
coach-skill-passenger-favourite = 乘客之选
coach-skill-passenger-favourite-description = 完美驾驶提升满意度
coach-skill-ecodriving = 环保驾驶
coach-skill-ecodriving-description = 更省燃油
skills-description = 点击某个等级来设置。再次点击已填满的最高等级可将其降低。
skills-max = 所有技能升满
skill-level = 等级 { $level }
skill-level-of = { $skill }：等级 { $level }/{ $max }
skill-long-distance = 长途运输
skill-long-distance-description = 解锁更长路线的任务
skill-high-value-cargo = 贵重货物
skill-high-value-cargo-description = 报酬更高的贵重货物
skill-fragile-cargo = 易碎货物
skill-fragile-cargo-description = 容易损坏的货物
skill-just-in-time = 加急运输
skill-just-in-time-description = 期限紧迫的加急任务
skill-ecodriving = 环保驾驶
skill-ecodriving-description = 更省燃油
adr = { $game ->
    [ats] 危险货物
   *[other] 危险货物 (ADR)
}
adr-description = 你可以运输的危险货物。
adr-all = 全部类别
adr-none = 无
adr-some = { $count }/{ $total } 个类别
adr-explosives = 爆炸物
adr-gases = 气体
adr-flammable-liquids = 易燃液体
adr-flammable-solids = 易燃固体
adr-toxic = 毒性和感染性物质
adr-corrosive = 腐蚀性物质
hq = 总部

## All data

all-data-intro = 存档中的每个单元及其中的每个值。先选类型，再选单元，然后选要修改的值。
all-data-search = 搜索所有值、字段和单元
all-data-search-count = { $count ->
    [0] 没有匹配项
   *[other] { $amount } 个匹配项
}
all-data-search-more = 前 { $count } 个匹配项
all-data-results = 搜索结果
all-data-kinds = 类型
all-data-units = 单元
all-data-values = 值
all-data-filter = 筛选类型
all-data-kind = 类型
all-data-count = 单元
all-data-unit = 单元
all-data-field = 字段
all-data-value = 值
all-data-items = { $count } 项
all-data-pick-value = 选择一个值
all-data-apply = 应用
all-data-revert = 还原
all-data-wrong-shape = 这个值应为{ $expected }，请输入这类值（文本要保留引号）。
all-data-view-values = 值
all-data-view-text = 文本
all-data-text-intro = 游戏读取的文件，包含你尚未保存的更改。可以编辑后点“应用”，或按 Ctrl+F 搜索。
all-data-text-intro-profile = 档案中的每个存档共用此文件，显示时不含你的卡车世界登录。可以编辑后点“应用”，或按 Ctrl+F 搜索。
all-data-text-game = 存档本身
all-data-text-info = 游戏存档列表显示的摘要：资金、等级、DLC
all-data-text-profile = 档案：公司和档案名称、头像、模组。档案中的每个存档都用它
all-data-text-label = { $file } 的文本
all-data-text-edited = 尚未应用
all-data-text-discard = 放弃编辑
all-data-text-apply-tooltip = 把你的改动变成待保存的更改，像在“值”中编辑一样检查。保存之前什么都不会写入。
all-data-text-busy = 请先应用或放弃你的编辑。
all-data-text-same = 和存档没有不同。
all-data-text-applied = 文本中的 { $count } 项更改已加入待保存的更改。
all-data-text-overridden = 你输入的 { $count } 个值也被其他更改（例如“所有技能升满”）设置了，以那些更改为准。撤销那些更改即可保留你的值。
all-data-text-problem-unreadable = { $line ->
    [0] 这段文本无法作为存档读取：可能缺少括号、冒号或引号。
   *[other] 第 { $line } 行无法作为存档的一部分读取：可能缺少括号、冒号或引号。
}
all-data-text-problem-units = { $line ->
    [0] 单元和这个存档的不一致。这里不能添加、删除或移动单元；副本也可能来自另一个存档，或来自游戏再次保存之前。
   *[other] 第 { $line } 行：单元和这个存档的不一致。这里不能添加、删除或移动单元；副本也可能来自另一个存档，或来自游戏再次保存之前。
}
all-data-text-problem-fields = { $line ->
    [0] { $unit } 的字段和存档的不一致：字段不能添加、删除、重命名或移动。
   *[other] 第 { $line } 行：{ $unit } 的字段和存档的不一致：字段不能添加、删除、重命名或移动。
}
all-data-text-problem-list = { $line ->
    [0] { $field } 不能在单个值和列表之间转换。
   *[other] 第 { $line } 行：{ $field } 不能在单个值和列表之间转换。
}
all-data-text-problem-shape = { $line ->
    [0] { $field } 应为{ $expected }，请输入这类值（文本要保留引号）。
   *[other] 第 { $line } 行：{ $field } 应为{ $expected }，请输入这类值（文本要保留引号）。
}
all-data-text-problem-empty = { $line ->
    [0] { $field } 中有一项没有值：可能缺了一行。
   *[other] 第 { $line } 行：{ $field } 中有一项没有值：可能缺了一行。
}
all-data-text-problem-login = 这里不能更改卡车世界登录。
all-data-save-copy = 保存副本…
all-data-save-copy-tooltip = 把 { $file } 保存为文本文件，可以用文本编辑器打开或留存。存档本身不会改变。
all-data-copied = 已保存 { $file } 的副本
all-data-copy-failed = 无法保存 { $file } 的副本
all-data-import = 导入…
all-data-import-tooltip = 从这个存档的 game.sii、info.sii 或 profile.sii 的副本（文本，或游戏写入的格式）中取出更改，供你检查和保存。
all-data-import-not-a-save = { $file } 不是 game.sii、info.sii 或 profile.sii。
shape-bool = true 或 false
shape-number = 数字
shape-text = 带引号的文本
shape-id = id 或名称
shape-vector = 括号中的数字
shape-value = 一个值

## Map

map-summary = 已到访 { $visited }/{ $count } 座城市
map-visit-all = 到访所有城市
map-visit-all-tooltip = 把每座城市都标记为已到访，就像你都开车经过一样。
map-visits = { $count ->
    [0] 未到访
   *[other] { $count } 次
}
column-visits = 到访
map-table = 城市
map-dealers = 卡车经销商
map-recruitments = 司机介绍所
map-dealers-summary = 已发现 { $unlocked }/{ $count } 家卡车经销商
map-recruitments-summary = 已发现 { $unlocked }/{ $count } 家司机介绍所
map-unlocked-count = 已发现 { $count } 家
map-unlocked-of = 已发现 { $unlocked }/{ $count }
map-unlock-dealers = 发现所有经销商
buy-online = 在线购买卡车
buy-online-locked = 未解锁
buy-online-unlocked = 已解锁
map-unlock-dealers-tooltip = 发现每座有卡车经销商的城市中的经销商，就像你都开车路过一样。
map-unlock-recruitments = 发现所有介绍所
map-unlock-recruitments-tooltip = 发现每座有司机介绍所的城市中的介绍所，就像你都开车路过一样。
map-needs-game = 发现所有经销商和介绍所需要在这台电脑上安装游戏：游戏数据记录了哪些城市有它们。
map-agencies-reading = 哪些城市有司机介绍所要从游戏地图中读取，会比其他数据稍晚一些。
column-dealer = 卡车经销商
column-recruitment = 司机介绍所
map-place-unlocked = 已发现
map-place-locked = 尚未发现
city-place-missing = 这座城市没有
city-place-unknown = 未知
city-visit = 标记为已到访
city-visit-tooltip = 把这座城市标记为已到访，就像你开车经过一样。
city-unlock = 标记为已发现
city-unlock-tooltip = 把它标记为已发现，就像你开车路过一样。
city-unvisit = 标记为未到访
city-unvisit-tooltip = 把这座城市标记为从未到访，就像新档案一样。下次你开车经过时游戏会重新计入。
city-lock = 锁定
city-lock-tooltip = 重新锁定它，就像你从未开车路过一样。
city-open-garage = 打开
city-show-on-map = 在地图上显示

## Garages

garages = 车库
garages-before = 原样
garages-after = { $bought ->
    [0] { $upgraded } 座已升级为大型
   *[other] { $upgraded ->
        [0] 买下 { $bought } 座，全部大型
       *[other] 买下 { $bought } 座、升级 { $upgraded } 座，全部大型
    }
}
garages-summary = { $count } 座城市 · 拥有 { $owned } 座 · 大型 { $large } 座
garages-upgrade-owned = 升级已有车库
garages-upgrade-owned-tooltip = 把你拥有的每座车库都升级为大型：5 辆卡车、5 名驾驶员。
garages-buy-all = 全部买下
garages-buy-all-tooltip = 买下每座城市的车库，全部大型。
garage-not-owned = 未拥有
garage-large = 大型
garage-slots = { $count } 个车位
garage-filled = { $filled }/{ $slots }
column-city = 城市
column-garage-size = 车库
column-trucks = 卡车
column-drivers = 驾驶员
garages-table = 车库

## Drivers

drivers-summary = { $count ->
    [0] 还没有雇用驾驶员
   *[other] { $count } 名驾驶员
} · { $maxed ->
    [0] 没有人已升满
   *[other] { $maxed } 名已升满
}
drivers-max-all = 所有驾驶员升满
drivers-max-all-tooltip = { $game ->
   *[other] 为每名已雇用的驾驶员把所有技能升到最高等级，并解锁所有危险货物类别。
}
drivers-maxed = { $count } 名驾驶员已升满
column-hometown = 家乡
column-location = 当前位置
column-experience = 经验
column-skills = 技能
column-adr = { $game ->
    [ats] 危险货物
   *[other] ADR
}
drivers-table = 驾驶员
skills-short = { $long } · { $value } · { $fragile } · { $urgent } · { $eco }
adr-count = { $count }/{ $total }

## Fleet

fleet-trucks = { $count ->
   *[other] { $amount } 辆卡车
}
fleet-worn = { $count ->
    [0] 全部状况良好
   *[other] { $amount } 辆需要修理
}
fleet-coaches = { $count ->
   *[other] { $amount } 辆客车
}
fleet-tab-trucks = 卡车 · { $count }
fleet-tab-coaches = 客车 · { $count }
fleet-summary = { $vehicles } · { $worn }
fleet-none = 你还没有自己的卡车
fleet-none-body = 在这里添加一辆，或者在游戏里的经销商处购买。
fleet-none-trailers = 你还没有自己的挂车
fleet-none-trailers-body = 在这里添加一辆，或者在游戏里的挂车经销商处购买。
repair-all = 全部修理
repairs = 修理
repairs-before = 有磨损
repairs-after = 已修理 { $count } 辆车
column-truck = 型号
column-plate = 车牌
column-garage = 车库
column-odometer = 里程表
column-wear = 磨损
repair = 修理
refuel-all = 加满所有油箱
refuel-all-tooltip = 给列表中每辆卡车或客车加满燃油。
column-fuel = 燃油
vehicle-in-use = 正在驾驶
vehicle-parked = 停在{ $city }
fuel = 燃油
fuel-before = 原样
fuel-after = 已加满 { $count } 个油箱
fleet-trailers = { $count ->
   *[other] { $amount } 辆挂车
}
fleet-tab-trailers = 挂车 · { $count }
no-garage = 无车库
percent = { $amount }%
amount-with-unit = { $amount } { $unit }
unit-km = km
unit-mi = mi
unit-kg = kg
unit-lb = lb
unit-t = t
trucks-table = 车辆
unknown-truck = 未知型号

move-garage-full = { $city } · 已满
move-what-truck = { $model } · { $plate }
move-what-driver = 来自{ $city }的驾驶员
driver-truck = 卡车
driver-truck-none = 无卡车
driver-truck-open = 打开卡车
garage-driver-open = 打开驾驶员
move-hint = 选择另一座车库，把它移过去。
move-with-driver = 它的驾驶员会一起移过去。
move-with-truck = 他们的卡车会一起移过去。
move-no-room = 没有其他车库有空车位。请在“车库”中购买或升级一座。
move-is-players = 这辆车是你正在开的：你开到哪里，它就在哪里。
current-job = 当前任务
current-job-summary = { $cargo }，运往{ $city }
current-job-no-deadline = 无截止时间
current-job-cancelled = 已取消
current-job-deadline = 截止时间
current-job-late = 已超时
current-job-remove-deadline = 移除截止时间
current-job-cancel = 取消任务
current-job-redirect = 更改目的地…
current-job-redirect-tip = 送到另一家公司，或送回任务开始的地方。
current-job-redirect-unavailable = 这类任务只能在游戏中更改。
current-job-destination = 目的地
job-destination-title = 更改目的地
job-destination-description = 选择要送达的公司。货物、挂车和报酬保持不变。选择任务开始的公司，不用离开场地就能完成任务。
job-destination-start = 任务开始的地方：{ $company }，{ $city }
current-job-cancelled-note = 保存时取消，不收取消费用。撤销可以恢复。
current-job-freight-market = 来自货运市场，用你的卡车拉公司的挂车。在这里取消不收费用。
current-job-external = 外部任务，用你的卡车拉公司的挂车。在这里取消不收费用。
current-job-quick-job = 快速任务，用的是公司的卡车。编辑器暂时还不能取消这类任务：请在游戏里取消。
current-job-own-trailer = 货物市场任务，用的是你自己的挂车。编辑器暂时还不能取消这类任务：请在游戏里取消。
current-job-special = 特种运输任务。编辑器不能取消这类任务：请在游戏里取消。

remove-truck = 移除卡车
remove-trailer = 移除挂车
remove-driver = 移除驾驶员
remove-garage = 移除车库
remove-tooltip = 保存时将它从你的公司移除。和在游戏里出售不同，你拿不到任何钱。撤销可以恢复。
remove-why-yours = 这辆车是你正在开的：它会保留。
remove-why-your-trailer = 你正拉着这辆挂车：它会保留。
remove-why-has-driver = 这辆卡车有驾驶员在开。请先移除或移走驾驶员。
remove-why-in-use = 这辆挂车正用于进行中的任务。
remove-why-headquarters = 这是你的总部。请先把另一座车库设为总部。
remove-why-not-empty = 请先移走或移除它的卡车、驾驶员和挂车。
remove-why-unknown = 这个存档的列表结构编辑器不认识（也许是更新的游戏版本？），所以它不会乱猜。
removal-before = 在你的公司中
removal-after = 已移除
copy-to-garage = 复制到车库
copy-tooltip = 保存时在你选择的车库里给公司添加一个副本：部件、涂装和磨损都相同，车牌是它自己的。撤销可以撤回。
copy-no-room = 你的车库都没有空位了：请在“车库”中购买或升级一座，或者腾出一个车位。
copy-change = 新副本
copy-change-before = 无
buy-truck = 添加卡车…
buy-truck-title = 添加卡车
buy-truck-description = 保存时给你的公司添加一辆新卡车，配置与游戏经销商出售的现成车型相同，放在有空车位的车库里。不花钱：你的资金保持不变。撤销可以撤回。
buy-truck-model = 卡车
buy-truck-option = { $chassis } · { $engine } · { $price }
buy-button = 添加
buy-truck-added = 已添加卡车：保存时加入你的公司。
buy-truck-choose = 选择一辆卡车和一座车库。
buy-reading = 正在读取游戏的经销商…
buy-needs-game = 卡车和挂车来自游戏自己的经销商，因此这台电脑上需要安装游戏（见“游戏设置”）。
buy-truck-no-room = 你的车库都没有空的卡车车位：请在“车库”中购买或升级一座，或者腾出一个车位。
buy-change = 新卡车
buy-change-many = { $count } 个，位于{ $place }
buy-trailer = 添加挂车…
buy-trailer-title = 添加挂车
buy-trailer-description = 保存时给你的公司添加一辆新挂车，配置与游戏经销商出售的现成车型相同，放在有空车位的车库里。不花钱：你的资金保持不变。撤销可以撤回。
buy-trailer-model = 挂车
buy-trailer-option = { $chassis } · { $price }
buy-trailer-option-train = { $chassis } · { $count } 节公路列车 · { $price }
buy-trailer-added = 已添加挂车：保存时加入你的公司。
buy-trailer-choose = 选择一辆挂车和一座车库。
buy-trailer-no-room = 你的车库都放不下更多挂车了（一座车库能放的挂车数等于它的卡车车位数）：请在“车库”中购买或升级一座。
buy-trailer-change = 新挂车
buy-coach = 添加客车…
buy-coach-title = 添加客车
buy-coach-description = 保存时给你添加一辆新客车，配置与游戏客车经销商出售的现成车型相同。不花钱：你的资金保持不变。撤销可以撤回。
buy-coach-model = 客车
buy-coach-added = 已添加客车：保存时加入你的客车。
buy-coach-choose = 选择一辆客车。
buy-coach-change = 新客车
hire-driver = 添加驾驶员…
hire-driver-title = 添加驾驶员
hire-driver-description = 保存时从这个存档里还可招募的驾驶员中选一名加入你的公司，放在有空驾驶员车位的车库里。不花钱：你的资金保持不变。撤销可以撤回。
hire-driver-option = { $levels ->
    [0] 无技能等级
   *[other] 技能共 { $levels } 级
} · { $experience } XP
hire-driver-skill = { $skill } { $level }
hire-driver-hazard = { $game ->
    [ats] 危险货物：{ $classes }
   *[other] ADR：{ $classes }
}
hire-driver-no-skills = 还没有技能
hire-driver-added = 已添加驾驶员：保存时加入你的公司。
hire-driver-choose = 选择一座车库和一名驾驶员。
hire-driver-no-room = 你的车库都没有空的驾驶员车位：请在“车库”中购买或升级一座，或者腾出一个车位。
hire-driver-none-left = 没有可添加的驾驶员了：这个存档里可招募的驾驶员都已经在你的公司里。
hire-driver-garage-full = 这座车库没有空的驾驶员车位。
hire-driver-quick = 添加驾驶员
hire-driver-quick-tooltip = 保存时把仍可招募的技能最高的驾驶员加入这座车库。不花钱。撤销可以撤回。想自己挑驾驶员，请在“驾驶员”中使用“添加驾驶员…”。
truck-driver = 驾驶员
truck-driver-none = 无驾驶员
truck-driver-you = 你
hire-driver-for-truck-tooltip = 保存时让仍可招募的技能最高的驾驶员来开这辆卡车。不花钱。撤销可以撤回。
hire-fill = 填满车库
hire-fill-tooltip = 保存时给每个空的驾驶员车位添加一名驾驶员，技能最高的分给还没有驾驶员的卡车（要添加 { $count } 名）。不花钱。撤销可以撤回。
hire-fill-done = 已添加 { $count } 名驾驶员：保存时加入你的公司。
hire-fill-ran-out = 有些车位仍然空着：这个存档里没有更多可招募的驾驶员了。
hire-fill-these = 填满驾驶员
hire-fill-these-tooltip = 保存时给这里每个空的驾驶员车位添加一名驾驶员，技能最高的分给还没有驾驶员的卡车。不花钱。撤销可以撤回。
hire-fill-these-no-room = 这里没有空的驾驶员车位可填。
buy-fill = 填满卡车…
buy-fill-title = 填满卡车
buy-fill-description = 保存时在这里的每个空卡车车位上放一辆你选的卡车，配置与游戏经销商出售的现成车型相同，每辆都有自己的车牌。不花钱：你的资金保持不变。撤销可以撤回。
buy-fill-count = { $trucks } 辆卡车，分布在 { $garages } 座车库
buy-fill-added = 已添加 { $count } 辆卡车：保存时加入你的公司。
buy-fill-no-room = 这里没有空的卡车车位可填。
buy-fill-choose = 选择一辆卡车。
hire-change = 新驾驶员
hire-change-after = { $count } 名驾驶员
coach-change-after = 你的客车
fleet-none-coaches = 你还没有自己的客车
fleet-none-coaches-body = 在这里添加一辆，或者在游戏里的客车经销商处购买。
copy-coach = 复制客车
copy-coach-tooltip = 保存时给你添加一辆它的副本：部件、涂装和磨损都相同，车牌是它自己的。撤销可以撤回。
change-career = 生涯
change-you = 你
change-cities = 城市
change-wear = { $part }磨损
change-on = 开启
changes-none = 和磁盘上的存档没有任何不同。
roads-what = 已探索道路
roads-count = { $count ->
   *[other] { $amount } 段道路
}
roads-none = 无
map-forget-roads = 清除已探索道路
map-forget-roads-tooltip = 地图上已探索的道路重新开始，就像新档案一样。去过的城市仍算去过。
map-discover-roads = 探索全部道路
map-discover-roads-tooltip = 把地图上每条道路和路口都标为已探索，包括你的地图 DLC 中的，数据来自游戏自己的地图。没去过的城市仍然算没去过。
map-discover-roads-needs-game = 需要这台电脑上安装了游戏：它的地图记录了道路的位置。
map-discover-roads-confirm-title = 探索全部道路？
map-discover-roads-confirm-body = 地图上每条道路和路口，包括你的地图 DLC 中的，都会标为已探索。游戏可能会把这些道路计入成就{ $game ->
    [ats] {""}
   *[other] （例如“探路者”：已探索道路 40,000 km）
}，但是否计入、何时计入尚不清楚。保存前都可以撤销，而且保存时会先备份存档。
map-view-driven = 已探索
map-view-not-driven = 尚未探索
map-view-undrivable = 无法驾驶的道路
map-view-hide-undrivable = 隐藏无法驾驶的道路
map-view-truck = 你的卡车
map-view-as-dots = 道路显示为点
map-view-garages = 你的车库
map-view-names = 城市名称
map-view-hide = 点击隐藏
map-view-show = 点击显示
map-view-drawing = 正在绘制地图…
map-view-needs-game = 需要这台电脑上安装了游戏：地图来自它的文件。
map-view-hint = 滚动缩放，拖动移动，点击打开
map-view-zoom-in = 放大
map-view-zoom-out = 缩小
map-view-fit = 整张地图
map-view-find = 查找城市…

# Truck and trailer details
plate-colours = 车牌颜色
plate-colours-pick = 选择…
plate-world-of-trucks = 你的卡车总是挂着你的卡车世界车牌：每次读取存档时，游戏都会把它装到属于你的那辆卡车上。在卡车世界网站中更改它：My page → Profile customization（选 Game default 则把车牌交还给游戏）。
plate-plain = 游戏自带车牌
plate-black-on-yellow = 黄底黑字
plate-black-on-white = 白底黑字
plate-white-on-black = 黑底白字
plate-white-on-blue = 蓝底白字
plate-white-on-red = 红底白字
plate-white-on-green = 绿底白字
plate-gold-on-black = 黑底金字
plate-custom = 其他颜色
truck-engine = 发动机
truck-transmission = 变速器
truck-part-pick = 选择…
truck-part-loading = 正在读取游戏…
preview-needs-game = 3D 视图需要在这台电脑上安装游戏。
preview-unknown = 无法以 3D 显示这辆车。它来自模组，或你未安装的 DLC。
preview-label = 3D 视图。方向键旋转，+ 和 − 缩放。
preview-hint = 拖动旋转。点击后滚动滚轮可缩放。
preview-hint-large = 拖动旋转，滚动滚轮缩放
preview-title = 3D 视图
preview-large = 放大查看
preview-missing = 有 { $count } 个部件未显示：它们来自模组或未安装的 DLC。
parts-title = 部件
parts-title-of = 部件：{ $name }
parts-area = 部位
parts-none = 无
parts-other-dlcs = 此存档没有的 DLC 中还有更多部件：{ $dlcs }
parts-change = 更换部件…
parts-change-tip = 更换保险杠、车灯、车轮等部件。
parts-needs-game = 需要在这台电脑上安装游戏。
parts-area-bumpers = 保险杠与护杠
parts-area-front = 车头与格栅
parts-area-lights = 灯光
parts-area-roof = 车顶
parts-area-mirrors = 后视镜
parts-area-cab = 车门与驾驶室侧面
parts-area-fenders = 挡泥板与挡泥片
parts-area-sides = 侧裙与油箱
parts-area-exhausts = 排气管
parts-area-rear = 车尾
parts-area-front-wheels = 前轮
parts-area-rear-wheels = 后轮
parts-area-interior = 驾驶室内部
parts-area-decorations = 装饰
parts-area-other = 其他
parts-slot-front-bumper = 前保险杠
parts-slot-rear-bumper = 后保险杠
parts-slot-bumper-bar = 保险杠护杆
parts-slot-front-bar = 前护杆
parts-slot-bull-bar = 防撞杠
parts-slot-air-dam = 前扰流板
parts-slot-headlight-guards = 前照灯护罩
parts-slot-side-sensor = 侧面传感器
parts-slot-grille = 格栅
parts-slot-lower-grille = 下格栅
parts-slot-grille-insert = 格栅嵌件
parts-slot-lower-grille-insert = 下格栅嵌件
parts-slot-grille-trim = 格栅饰条
parts-slot-lower-grille-trim = 下格栅饰条
parts-slot-windscreen-bar = 挡风玻璃下护杆
parts-slot-windscreen-trim = 挡风玻璃饰条
parts-slot-front-logo = 前标志
parts-slot-lower-front-logo = 下前标志
parts-slot-front-badge = 前徽章
parts-slot-front-banner = 前横幅
parts-slot-front-trim = 前饰板
parts-slot-front-equipment = 前部设备
parts-slot-hood = 引擎盖
parts-slot-hood-ornament = 引擎盖立标
parts-slot-stone-guard = 防石网
parts-slot-bug-deflector = 挡虫板
parts-slot-fender-guards = 翼子板护板
parts-slot-headlights = 前照灯
parts-slot-bumper-lights = 保险杠灯
parts-slot-grille-lights = 格栅灯
parts-slot-upper-lights = 上部前灯
parts-slot-turn-signals = 转向灯
parts-slot-rear-lights = 尾灯
parts-slot-beacon = 警示灯
parts-slot-chassis-beacon = 底盘警示灯
parts-slot-roof-marker-lights = 车顶示廓灯
parts-slot-side-marker-lights = 侧示廓灯
parts-slot-side-reflectors = 侧反射器
parts-slot-sun-visor = 遮阳板
parts-slot-roof-bar = 车顶护杆
parts-slot-roof-fairing = 车顶导流罩
parts-slot-roof-deflector = 车顶导流板
parts-slot-roof-window = 天窗
parts-slot-left-horn = 左喇叭
parts-slot-right-horn = 右喇叭
parts-slot-horns = 喇叭
parts-slot-side-mirrors = 侧后视镜
parts-slot-front-mirror = 前视镜
parts-slot-kerb-mirror = 路缘镜
parts-slot-left-front-mirror = 左前视镜
parts-slot-right-front-mirror = 右前视镜
parts-slot-mirror-guards = 后视镜护罩
parts-slot-inside-mirror = 车内后视镜
parts-slot-door-handles = 门把手
parts-slot-steps = 踏板
parts-slot-cab-steps = 驾驶室踏板
parts-slot-doors = 车门
parts-slot-side-panels = 侧板
parts-slot-side-badge = 侧徽章
parts-slot-side-logo = 侧标志
parts-slot-power-badge = 功率徽章
parts-slot-side-deflectors = 侧导流板
parts-slot-corner-deflectors = 角导流板
parts-slot-side-trim = 侧饰条
parts-slot-decals = 贴花
parts-slot-warning-sticker = 警告贴纸
parts-slot-handrails = 扶手
parts-slot-windscreen = 挡风玻璃
parts-slot-air-filters = 空气滤清器
parts-slot-air-intake = 进气口
parts-slot-air-filter-cover = 空气滤清器盖
parts-slot-front-fenders-cab = 前翼子板（驾驶室）
parts-slot-front-fenders-chassis = 前翼子板（底盘）
parts-slot-rear-fenders = 后翼子板
parts-slot-rear-fender-tops = 后翼子板（顶部）
parts-slot-front-mudflaps = 前挡泥板
parts-slot-rear-mudflaps = 后挡泥板
parts-slot-mudflaps = 挡泥板
parts-slot-mudguards = 挡泥护板
parts-slot-side-skirts = 侧裙板
parts-slot-side-skirt-bars = 侧裙护杆
parts-slot-side-skirt-holders = 侧裙支架
parts-slot-fuel-tank = 油箱
parts-slot-air-tank = 储气罐
parts-slot-exhaust = 排气管
parts-slot-left-exhaust = 左排气管
parts-slot-middle-exhaust = 中排气管
parts-slot-right-exhaust = 右排气管
parts-slot-chassis-cover = 底盘盖板
parts-slot-trailer-cables = 挂车线缆
parts-slot-headache-rack = 驾驶室后护栏
parts-slot-back-of-cab = 驾驶室后部
parts-slot-rear-window = 后窗
parts-slot-rear-panel = 后面板
parts-slot-rear-badge = 后徽章
parts-slot-rear-logo = 后标志
parts-slot-destination-sign = 目的地显示屏
parts-slot-tyres = 轮胎
parts-slot-rims = 轮辋
parts-slot-hubs = 轮毂
parts-slot-wheel-nuts = 车轮螺母
parts-slot-wheel-covers = 轮罩
parts-slot-steering-wheel = 方向盘
parts-slot-driver-seat = 驾驶座
parts-slot-passenger-seat = 副驾驶座
parts-slot-passenger-seats = 乘客座椅
parts-slot-carpet = 地毯
parts-slot-curtains = 窗帘
parts-slot-windscreen-curtain = 挡风玻璃窗帘
parts-slot-door-trim = 车门饰板
parts-slot-window-trim = 车窗饰条
parts-slot-interior-trim = 内饰板
parts-slot-display = 显示屏
parts-slot-lit-sign = 灯牌
parts-slot-interior-lights = 车内照明
parts-slot-dashboard-space = 仪表台摆件位
parts-slot-cup-holders = 杯架
parts-slot-windscreen-space = 挡风玻璃摆件位
parts-slot-phone = 手机或导航仪
parts-slot-cabinet = 储物柜
parts-slot-in-cup-holder = 杯架里
parts-slot-pillow = 枕头
parts-slot-windscreen-sign = 挡风玻璃标牌
parts-slot-on-air-vent = 出风口上
parts-slot-on-bed = 床上
parts-slot-large-item = 大摆件
parts-slot-small-item = 小摆件
parts-slot-on-seat = 座椅上
parts-slot-on-dashboard = 仪表台上
parts-slot-hanging = 挂饰
parts-slot-left-flag = 左旗帜
parts-slot-right-flag = 右旗帜
parts-slot-front-left-flag = 左前旗帜
parts-slot-front-right-flag = 右前旗帜
parts-slot-other = 其他部件
outfit-change = 部件与喷漆
outfit-before = 原有
outfit-after = 已复制的
outfit-copy = 复制部件与喷漆
outfit-copy-tooltip = 然后粘贴到同型号的另一辆车上，可以在此存档或其他存档中。
outfit-wear = 粘贴部件与喷漆
outfit-paste = 粘贴
outfit-wear-tooltip = 用复制的部件和喷漆替换原有的。
outfit-why-none = 请先复制另一辆同型号车辆的部件与喷漆。
outfit-why-model = 复制的内容来自另一个型号。
outfit-why-format = 复制的内容来自另一个游戏版本的存档。
outfit-why-dlc = 复制的内容需要此存档没有的 DLC。
outfit-copied = 已复制部件与喷漆
paint = 喷漆
paint-job = 涂装
paint-job-pick = 选择涂装
paint-base = 底色
paint-colour-1 = 颜色 1
paint-colour-2 = 颜色 2
paint-colour-3 = 颜色 3
paint-locked = 这款涂装的颜色由游戏决定。
saved-colours = 已存颜色
saved-colours-count = { $count ->
    [0] 无
   *[other] { $count } 种颜色
}
saved-colours-open = 已存颜色…
saved-colours-description = 游戏喷漆界面中保存的颜色，全公司通用：共 8 组，每组最多 4 种颜色（游戏会把一款涂装的颜色存在一起；单色只用第一种）。它们会作为快捷选项出现在每辆车的喷漆中。
saved-colours-slot = 已存颜色 { $slot }
saved-colours-colour = 已存颜色 { $slot }，颜色 { $colour }
saved-colours-copy = 复制为文本
saved-colours-copy-tooltip = 把颜色复制为文本以便分享：每组已存颜色为 #RRGGBB，同组的颜色用 / 连接。
saved-colours-copied = 已复制颜色
saved-colours-paste = 粘贴文本
saved-colours-paste-tooltip = 从剪贴板读取以文本分享的颜色（#RRGGBB，同组用 / 连接，空组用 -），从第一组已存颜色开始填入。
saved-colours-not-colours = 剪贴板里不是颜色文本：每组已存颜色应为 #RRGGBB，用空格分隔。
truck-badge = 侧面徽标
truck-remove-badge = 移除
truck-remove-badge-tooltip = 去掉驾驶室两侧的发动机徽标（车头的徽标保留）。
trailer-load = 载货
trailer-cargo = 货物
trailer-empty-weight = 皮重
trailer-countries = { $game ->
    [ats] 州
   *[other] 国家
}
trailer-everywhere = 所有地区
trailer-allow-everywhere = 允许所有地区
edit-restricted = { $game ->
    [ats] 仅限部分州
   *[other] 仅限部分国家
}
edit-unrestricted = 所有地区
edit-fuel = 燃油 { $percent }%
edit-badge = 带侧面徽标
edit-no-badge = 无侧面徽标
edit-plate = { $plate } · { $colours }
edit-wear = { $part }磨损 { $percent }%

# Profile tools
profile-tools-open = 档案工具…
profile-tools-title = 档案“{ $name }”
profile-tools-backup = 备份档案
profile-tools-backup-description = 整个档案的副本（所有存档、照片和设置），和其他备份放在一起。
profile-tools-backup-now = 立即备份
profile-tools-backed-up = 已备份（{ $size } MB）。
profile-tools-copy = 复制档案
profile-tools-copy-description = 使用新名称新建第二个档案，内容与当前档案一致。它创建在这台电脑上（Steam 云只显示游戏自己创建的档案），并且不带你的卡车世界登录：如有需要，在游戏中关联即可。
profile-tools-copy-suggestion = { $name } 副本
profile-tools-copy-now = 复制档案
profile-tools-copied = 已创建“{ $name }”。它已出现在游戏的档案列表中。
profile-tools-copy-name-empty = 给副本起个名字。
profile-tools-copy-name-taken = 已有同名档案。
profile-tools-copy-no-documents = 找不到游戏在“文档”中的文件夹。先启动一次游戏，然后再试。
profile-tools-settings = 复制设置
profile-tools-settings-description = 用当前档案的画面、控制和游戏选项覆盖到目标档案。目标档案原有的设置会先备份。
profile-tools-settings-pick = 选择目标档案…
profile-tools-settings-now = 复制设置
profile-tools-settings-copied = 已复制到“{ $name }”。
profile-tools-settings-none = 没有其他可以复制设置过去的档案。
profile-tools-running = 请先关闭游戏：游戏退出时会写入档案。
profile-tools-failed = 操作失败：{ $error }

# The player's truck and position
player-truck = 你的卡车
player-truck-row = 使用情况
player-truck-yours = 正在驾驶
player-drive = 设为当前驾驶车辆
player-drive-tooltip = 把它设为你的卡车：原来驾驶它的人会得到你的卡车，它所在的车库成为你的总部。读取存档时它会在你的位置。
player-why-on-job = 请先完成或取消进行中的任务。
player-why-not-in-garage = 只有车库里的卡车才能设为你的卡车。
player-position = 你的位置
player-position-somewhere = 地图上某处
player-position-from = { $place }，与“{ $save }”中相同
player-position-now = 你的卡车在{ $place }。
player-position-away = 你的卡车在路上，不在任何城市附近。
player-position-no-truck = 你还没有自己的卡车。
player-position-unknown = 存档中没有记录你的卡车在哪里。
player-quick-travel = 读取存档时快速前往
player-quick-travel-tooltip = 读取存档时，游戏会提示“检测到游戏更改”，让你为卡车（和客车）免费选择任意一座去过的城市。任务进行中时不可用，因此不会取消任何任务。
player-quick-travel-asked = 读取存档时，游戏会提示“检测到游戏更改”，让你为卡车（和客车）免费选择一座城市。撤销可以取消。
player-quick-travel-after = 读取存档时快速前往
player-quick-travel-unavailable = 这个存档无法让游戏进行快速前往（游戏版本较旧）。
player-why-no-truck = 快速前往移动的是你自己的车辆，所以你需要有一辆自己的卡车。
player-move = 移到另一个存档中的位置…
player-move-pick = 选择存档…
player-move-description = 你的卡车会移到它在这个档案另一个存档中的位置。
player-move-reading = 正在读取“{ $save }”…
player-move-no-position = “{ $save }”中没有记录你的卡车在哪里。
player-move-hitched = 请先在游戏中卸下挂车：它也需要一个位置。

# Your day
day-section = 你的一天
day-description = 你驾驶了多久、你的交通违法记录，以及时钟。这里的更改和其他更改一样，在保存时写入。
day-since-break = 距上次休息
day-rest = 休息
day-rest-tooltip = 就像睡过一觉：不疲劳，也无需休息。
day-rest-what = 疲劳
day-rested = 已休息
day-record = 违法记录
day-record-summary = { $count ->
    [0] 无违法
   *[other] { $count } 次违法，罚款 { $amount }
}
day-record-clear-button = 清除记录
day-record-tooltip = 清除记录中的所有违法。已缴的罚款不会退还。
day-record-clear = 无违法
day-cargo-damage = 货损
day-repair-cargo = 修复货物
day-time = 时间
day-time-on-job = 调整时钟会让你的任务延误。
day-skip-morning = 早上（08:00）
day-skip-noon = 中午（12:00）
day-skip-evening = 傍晚（18:00）
day-skip-night = 夜晚（22:00）
day-and-time = { $day } { $time }
day-monday = 周一
day-tuesday = 周二
day-wednesday = 周三
day-thursday = 周四
day-friday = 周五
day-saturday = 周六
day-sunday = 周日
duration-minutes = { $minutes } 分钟
duration-hours = { $hours } 小时 { $minutes } 分钟
player-trailer = 你的挂车
player-trailer-row = 使用情况
player-trailer-none = 无
player-trailer-yours = 你正在使用这辆挂车
player-pull = 设为正在使用的挂车
player-pull-tooltip = 把它设为你正在使用的挂车。如果挂车没有连上，请在游戏中连接。

# Picking rows
picks-count = 已选中 { $count } 个
picks-max = 技能升满
picks-large = 升级为大型车库
picks-move = 移到车库…
picks-refuel = 加满油箱
picks-remove = 移除
picks-moved = 已移动 { $moved } 个，共 { $count } 个：其余的放不下。
picks-removed = 已移除 { $removed } 个，共 { $count } 个：其余的无法移除（打开查看原因）。
picks-moved-all = 已全部移动（{ $count } 个）。
picks-removed-all = 已全部移除（{ $count } 个）。
picks-clear = 清除
picks-done-repair = 已修理 { $count } 辆车
picks-done-refuel = 已加满 { $count } 个油箱
picks-done-max = 已将 { $count } 名驾驶员的技能升满
picks-done-large = 已将 { $count } 座车库升级为大型车库
picks-done-body = 撤销可以取消。保存前不会写入任何内容。
picks-all = 选中显示的所有行
picks-row = 选中 { $name }
picks-unlock-dealers = 标记经销商为已发现
picks-lock-dealers = 标记经销商为未发现
picks-unlock-agencies = 标记司机介绍所为已发现
picks-lock-agencies = 标记司机介绍所为未发现
picks-done-changed = 已更改 { $count } 行
picks-done-nothing = 无需更改：你选中的行已经是这样了。

## Statistics
page-statistics = 统计数据
page-coach-career = 客车生涯
stats-deliveries = 运输
stats-income = 运输收入
stats-xp = 运输所得经验
stats-driven = 总行驶里程
stats-days = 在路上的天数
stats-average = 平均每次运输
stats-favourite = 运得最多
stats-favourite-value = { $cargo }（{ $count }）
stats-cancelled = 已取消的任务
stats-note = 来自游戏的运输记录。只读：这些数字由游戏自己记录。
stats-search = 按货物或城市搜索
stats-filter-damaged = 有货损
stats-table = 运输
stats-none = 还没有运输
stats-none-body = 你运送的每批货物都会显示在这里，最新的在前。
stats-when = { $days ->
    [0] 今天
    [1] 昨天
   *[other] { $days } 天前
}
column-when = 时间
column-income = 收入
column-xp = 经验
column-damage = 货损
column-passengers = 乘客
column-satisfaction = 满意度
coach-earned = 客车服务收入
coach-log-note = 来自游戏的客车任务记录。只读：这些数字由游戏自己记录。
coach-log-search = 按城市搜索
coach-log-table = 客车服务
coach-log-none = 还没有客车服务
coach-log-none-body = 你驾驶的每次客车服务都会显示在这里，最新的在前。

## What the save needs
needs = DLC 和模组
needs-description = { $mods ->
    [0] 这个存档用到了 { $dlcs } 个 DLC。只有装好它需要的那些，游戏才能载入它。
   *[other] 这个存档用到了 { $dlcs } 个 DLC 和 { $mods } 个模组。只有装好它需要的那些，游戏才能载入它。
}
needs-unknown = 没有游戏就无法检查。请在设置中选择游戏文件夹。
needs-all-here = 存档用到的内容全都已安装。
needs-missing = 缺少 { $count } 个存档需要的内容。请安装，否则游戏无法载入这个存档：
needs-missing-extras = 缺少 { $count } 个附加内容（没有它们也能载入存档）：
needs-mods = 模组
needs-installed = 已安装
needs-not-installed = 未安装

## Gallery: viewpoints and photo trophies (the game's words)

gallery-viewpoint = 观光点
gallery-viewpoints = 观光点
gallery-photo-trophy = 纪念照
gallery-photo-trophies = 纪念照
gallery-visited = 已到访
gallery-found = 已发现，未观看
gallery-not-found = 尚未发现
gallery-captured = 已拍摄
gallery-not-captured = 尚未拍摄
gallery-visited-of = 已到访 { $visited }/{ $count }
gallery-viewpoints-summary = 已到访 { $visited }/{ $count } 个观光点
gallery-photo-trophies-summary = 已拍摄 { $captured }/{ $count } 张纪念照
gallery-where-kept = 观光点保存在存档中，所以每个存档各有一份。纪念照保存在档案中，由它的所有存档共享。
gallery-column-name = 名称
gallery-column-kind = 类型
gallery-column-country = { $game ->
    [ats] 州
   *[other] 国家
}
gallery-column-progress = 进度
gallery-filter-viewpoints = 观光点
gallery-filter-photo-trophies = 纪念照
gallery-filter-to-do = 尚未完成
gallery-search = { $game ->
    [ats] 按名称或州搜索
   *[other] 按名称或国家搜索
}
gallery-table = 观光点和纪念照
gallery-visit-all = 到访所有观光点
gallery-visit-all-tooltip = 把所有观光点标记为已到访，就像你逐一观看过一样。之后画廊就能播放它们全部。
gallery-visit = 标记为已到访
gallery-visit-tooltip = 就像你观看过一样：它计为已到访，画廊也能播放它。
gallery-forget = 标记为未发现
gallery-forget-tooltip = 就像你从未去过：下次开车经过时，游戏会重新发现它。
gallery-needs-game = 画廊需要这台电脑上装有游戏：观光点和纪念照的列表来自游戏数据。
gallery-photo-trophy-note = 纪念照是你自己拍的照片，保存在档案中，所以编辑器只能显示它们：想获得一张，就在游戏中给它拍张照片。
gallery-map-not-read = 游戏地图仍在读取中，或者没有找到。
gallery-map-hover = { $name }：{ $progress }

## Live: the running game (the truck on the map, the drive in numbers)
page-live = 实时
map-view-live = 实时位置
unit-kmh = km/h
unit-mph = mph
unit-l = l
unit-gal = gal
live-setup = 实时查看你的驾驶
live-setup-description = 你在地图上的位置、车速、燃油和任务，以及刚刚发生的事。游戏通过它文件夹里的一个小插件把这些告诉编辑器。
live-plugin-not-added = 插件还不在游戏文件夹中。
live-plugin-added = 插件已在游戏文件夹中。启动游戏（如果已在运行，请重启），然后开车。
live-plugin-add = 将插件添加到游戏
live-plugin-add-tooltip = 把插件放进游戏文件夹（bin\win_x64\plugins）。游戏下次启动时会载入它。
live-plugin-remove = 移除插件
live-plugin-failed = 操作失败：{ $error }
live-needs-game-folder = 没有找到游戏文件夹。请先在游戏设置中选择。
live-needs-plugin-file = 这个版本的编辑器不带插件。正式发布的编辑器带有插件。
live-follow = 跟随玩家
live-map-window-title = 实时地图 — { $app }
live-map-window-open = 在单独的窗口中打开实时地图
live-map-window-waiting = 正在等待游戏。编辑器的“实时”页面会说明如何添加插件。
live-map-window-settings = 地图窗口设置
live-settings = 实时设置
live-north-up = 北方朝上
live-north-up-note = 地图跟随你时，北方始终在上方。关闭后，地图会随你的行驶方向转动。
live-hide-undrivable-note = 和游戏自带的地图一样：不显示卡车无法到达的街道和道路。仍有些实验性。
live-settings-panels = 面板
live-settings-map = 地图上
live-part-speed = 车速和限速
live-part-drive = 燃油、休息和时间
live-part-truck = 车辆磨损
live-part-job = 任务
live-part-driven = 已探索道路
live-part-not-driven = 尚未探索的道路
live-part-trail = 本次行驶的道路
live-part-destination = 任务目的地
live-part-saved-truck = 上次存档的位置
live-gear = 挡位
live-gear-neutral = N
live-gear-reverse = R{ $gear }
live-fuel = 燃油
live-rest = 距下次休息
live-job-pays = 报酬
live-job-distance-left = 剩余距离
live-job-time-left = 剩余时间
live-job-late = 已迟到
live-percent = { $percent }%
live-events-none = 运输、罚款、过路费和渡轮会在发生时显示在这里。
live-event-delivered = 已送达：{ $amount }，{ $xp } XP
live-event-cancelled = 任务已取消：罚金 { $amount }
live-event-fined = 罚款：{ $amount }
live-event-toll = 过路费：{ $amount }
live-event-ferry = 渡轮：{ $from } → { $to }，{ $amount }
live-event-train = 火车：{ $from } → { $to }，{ $amount }
live-coach = 客车服务
live-coach-note = 来自你最新的存档：游戏只实时报告货运任务，所以这里在游戏存档时才会更新。
live-coach-stage-value = { $stage }/{ $stages }
live-state-driving = 驾驶中
live-state-paused = 已暂停
live-state-off = 未运行
live-experimental = 实验性
live-over-limit = 超出限速
live-cruise = 巡航
live-fuel-value = { $amount } · { $range }
live-job-cargo = { $cargo } · { $weight }
live-session = 本次游戏
live-session-driven = 行驶
live-session-earned = 收入
live-session-xp = 经验
live-session-costs = 罚款和过路费
live-session-needs-update = 游戏中的插件是旧版，不会统计这些。请从“插件”菜单更新；游戏下次启动时会载入新版。
live-plugin = 插件
live-plugin-title = 实时插件
live-plugin-state-in-use = 在游戏文件夹中，正被运行中的游戏使用。
live-plugin-state-removed-in-use = 已移除。在你关闭游戏之前，运行中的游戏会继续使用它。
live-plugin-older = 这个编辑器带有更新版本的插件。
live-plugin-update = 更新插件
live-plugin-open-folder = 打开文件夹
live-plugin-in-use-note = 你随时可以移除插件。正在运行的游戏会继续使用它直到关闭，之后不会再载入。
live-step-start = 启动游戏
live-step-start-note = 游戏每次都会请你确认它使用 SDK 功能：选择“确定”。
live-step-drive = 开车
live-step-drive-note = 这个页面会自动填充。
live-facts = 插件做什么
live-fact-reads = 它只读取数据。
live-fact-reads-note = 它使用游戏自己的 SDK，而 SDK 无法更改游戏或你的存档。
live-fact-local = 数据不会离开这台电脑。
live-fact-local-note = 它只与这台电脑上的编辑器通信。
live-fact-remove = 你随时可以移除它。
live-fact-remove-note = 在本页的“插件”菜单中移除，游戏运行时也可以。
sidebar-live = 游戏
live-vehicle = 你的车辆
live-other-game = { $running } 正在运行，但打开的存档来自 { $open }，所以地图不对，也不会显示你的位置。打开一个 { $running } 存档即可看到你在哪里。

## Wrapped: the career as a story of slides. The `wrapped-label-…` to `wrapped-fines-thousands`
## messages are drawn on the slides themselves, large: keep them short.

page-wrapped = 生涯回顾
wrapped-reading = 正在推算你的路线…
wrapped-previous = 上一张幻灯片
wrapped-next = 下一张幻灯片
wrapped-play = 播放
wrapped-pause = 暂停
wrapped-position = 第 { $slide } 张，共 { $count } 张
wrapped-colour = 颜色
wrapped-accent-amber = 琥珀色
wrapped-accent-orange = 橙色
wrapped-accent-pink = 粉色
wrapped-accent-violet = 紫色
wrapped-accent-sky = 天蓝色
wrapped-accent-mint = 薄荷绿
wrapped-accent-lime = 青柠绿
wrapped-slides = 幻灯片
wrapped-slide-cover = 封面
wrapped-slide-card = 总结卡片
wrapped-title = 标题
wrapped-language = 语言
wrapped-language-app = 与编辑器相同
wrapped-options = 选项
wrapped-light = 浅色
wrapped-hide-bank = 隐藏银行余额
wrapped-credit = { $app } · { $link }
wrapped-about-trips = 关于行程
wrapped-reset = 重置
wrapped-reset-hint = 恢复默认的颜色、标题、语言、选项和幻灯片。
wrapped-export-picture = 导出这张幻灯片…
wrapped-export-picture-hint = 将这张幻灯片导出为 1080 × 1920 的 PNG。
wrapped-exported-picture = 已保存为 { $file }
wrapped-export-pictures = 导出全部幻灯片…
wrapped-export-pictures-hint = 将全部幻灯片导出为 1080 × 1920 的 PNG。
wrapped-export-film = 导出视频…
wrapped-export-film-hint = 将整个故事导出为视频或 GIF。
wrapped-export-film-needs-ffmpeg = 导出视频需要 ffmpeg，但它尚未安装。请安装后重启编辑器。
wrapped-ffmpeg-about = 导出视频需要 ffmpeg，一个免费工具。
wrapped-ffmpeg-install = 安装 ffmpeg
wrapped-ffmpeg-install-hint = 通过 Windows 的包管理器 winget 下载，约 100 MB。
wrapped-ffmpeg-installing = 正在安装 ffmpeg… 可能需要几分钟。
wrapped-ffmpeg-failed = 无法安装 ffmpeg。{ $error } 也可以从 ffmpeg.org 下载，然后重启编辑器。
wrapped-film-mp4 = MP4
wrapped-film-webm = WebM
wrapped-film-gif = GIF
wrapped-export-folder = 导出到这里
wrapped-exporting = 正在导出… { $percent }%
wrapped-exported-pictures = 已将 { $count } 张幻灯片保存到 { $folder }
wrapped-exported-film = 视频已保存为 { $file }
wrapped-export-failed = 无法导出：{ $error }
wrapped-note = 封面上的行程是推测出来的：沿你已探索道路的最短路线。存档只记录运输的起点和终点，不记录路线。
wrapped-money = { $currency }{ $amount }
wrapped-times = { $count } 次
wrapped-label-distance = 里程
wrapped-label-trucks = 你的卡车
wrapped-label-time = 时间
wrapped-label-cargo = 货物
wrapped-label-borders = 足迹
wrapped-label-haul = 最长运输
wrapped-label-fines = 罚款
wrapped-label-road = 路途中
wrapped-label-business = 生意
wrapped-label-class = 司机类型
wrapped-cover-lead = 一路走来的每一条路。
wrapped-cover-home = 总部位于{ $city }
wrapped-distance-before = 你开着卡车行驶了
wrapped-distance-after = { $unit ->
        [mi] 英里。
       *[km] 公里。
    }
wrapped-laps = 相当于绕地球 { $laps } 圈。
wrapped-coach = 另外还驾驶客车行驶了 { $distance }，运送了 { $passengers ->
       *[other] { $shown } 名乘客
    }。
wrapped-trucks-headline = { $deliveries } 次运输中，有 { $in_brand } 次开的是 { $brand }。
wrapped-trucks-owned = { $owned ->
       *[other] 你拥有 { $shown } 辆卡车，开过 { $used } 辆。
    }
wrapped-hours-lead = 小时真实驾驶时间。
wrapped-game-days = 游戏内天数，约 { $years } 年
wrapped-workshops = 次维修
wrapped-fuel-stops = 次加油
wrapped-cargo-headline = { $cargo }，{ $count } 次。
wrapped-cargo-never-twice = 从没运过重样的货。
wrapped-cargo-kinds = 共运过 { $kinds } 种货物。
wrapped-borders-headline = { $cities } 座城市，{ $game ->
        [ats] { $regions } 个州
       *[ets2] { $regions } 个国家
    }。
wrapped-borders-lead = 运输最多的目的地：
wrapped-haul-headline = 从{ $from }到{ $to }
wrapped-haul-about = { $cargo }，{ $distance }，一趟任务跑完。
wrapped-haul-damaged = 到达时损坏 { $damage }%。
wrapped-haul-unpaid = 你分文未得。
wrapped-fines-lead = { $offences ->
       *[other] { $shown } 次违法，平均每 { $distance } 一次。
    }
wrapped-offence-collision = 碰撞
wrapped-offence-no-sleep = 疲劳驾驶
wrapped-offence-wrong-way = 逆行
wrapped-offence-speed-camera = 测速摄像头
wrapped-offence-no-lights = 未开大灯
wrapped-offence-red-light = 闯红灯
wrapped-offence-speeding = 超速被拦
wrapped-offence-weighing = 逃避称重
wrapped-offence-trailer = 使用非法挂车
wrapped-offence-inspection = 逃避检查
wrapped-offence-border = 非法入境
wrapped-offence-hard-shoulder = 占用硬路肩
wrapped-offence-damaged-vehicle = 驾驶故障车辆
wrapped-offence-other = 其他违法
wrapped-road-headline = { $ferries ->
        [none] 燃油与碰撞。
       *[some] 燃油、碰撞与渡轮。
    }
wrapped-fuel-litres = { $amount } L
wrapped-fuel-gallons = { $amount } gal
wrapped-fuel-per-100 = 柴油，约每 100 km { $amount } L
wrapped-fuel-mpg = 柴油，约每加仑 { $amount } 英里
wrapped-collisions = 次碰撞
wrapped-ferries = 次渡轮和火车，共 { $routes } 条线路
wrapped-earned = 由你亲自赚得。
wrapped-earned-with-drivers = 由你亲自赚得。你的 { $drivers ->
       *[other] { $shown } 名驾驶员
    }赚了 { $revenue }。
wrapped-best-job = 报酬最高的任务
wrapped-best-job-line = { $cargo }，{ $distance }，{ $income }
wrapped-bank = 银行存款
wrapped-bank-beyond = 我们就不多问了。
wrapped-bank-earned = 付完账单之后。
wrapped-class-lead = { $class ->
       *[other] 所以你是
    }
wrapped-class-fresh-start = 新手上路
wrapped-class-amber-gambler = 黄灯赌徒
wrapped-class-lead-foot = 地板油狂人
wrapped-class-model-citizen = 模范公民
wrapped-class-long-hauler = 长途老手
wrapped-class-road-regular = 公路常客
wrapped-why-fresh-start = { $deliveries ->
        [0] 还没有运输。
       *[other] 目前 { $deliveries } 次运输，才刚起步。
    }
wrapped-why-amber-gambler = { $deliveries } 次运输闯了 { $red_lights } 次红灯，{ $speeding } 次超速罚款，{ $wrong_way } 次逆行。
wrapped-why-lead-foot = { $deliveries } 次运输，{ $speeding } 次超速罚款。
wrapped-why-model-citizen = { $deliveries } 次运输，一张罚单都没有。
wrapped-why-long-hauler = 你专接横跨整张地图的任务。
wrapped-why-road-regular = { $deliveries } 次运输，{ $offences } 张罚单，依然在路上。
wrapped-caption-distance = { $unit ->
        [mi] { $count ->
           *[other] 英里
        }
       *[km] { $count ->
           *[other] 公里
        }
    }
wrapped-caption-deliveries = { $count ->
       *[other] 次运输
    }
wrapped-caption-cities = { $count ->
       *[other] 座城市
    }
wrapped-caption-regions = { $game ->
        [ats] { $count ->
           *[other] 个州
        }
       *[ets2] { $count ->
           *[other] 个国家
        }
    }
wrapped-caption-fines = 罚款
wrapped-caption-class = 司机类型
wrapped-fines-thousands = { $currency }{ $amount }k

