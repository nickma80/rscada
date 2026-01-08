# RScada 产品需求文档 (PRD)

## 1. 产品概述

### 1.1 产品愿景
RScada 是一个基于 Rust 技术栈打造的现代化桌面版 SCADA/HMI 系统。它借鉴了 FUXA 灵活的功能逻辑（Web 组态的易用性），结合 Rust 的高性能与内存安全特性，提供一个跨平台（Windows, Linux, macOS）、高可靠的工业自动化监控解决方案。

系统采用**编辑器 (Editor)** 与 **运行时 (Runtime)** 分离的架构设计，确保开发环境与生产环境的解耦，同时提供流畅的"一键发布"体验。

### 1.2 目标用户
- 工业自动化工程师
- 系统集成商
- 设备制造商
- 工厂运维人员
- 物联网开发者

### 1.3 核心价值主张
1.  **高性能桌面体验**：利用 Rust 的零成本抽象和异步特性，提供远超 Web 方案的运行时性能和资源效率。
2.  **双应用架构**：
    *   **Editor**：专注于场景编辑、设备配置与逻辑编排。
    *   **Runtime**：专注于高性能数据采集、实时监控与报警处理。
3.  **无缝发布**：编辑器支持一键发布工程，自动切换至运行时程序进行预览或生产运行。
4.  **现代数据存储**：集成 **SurrealDB** 作为核心数据存储引擎，统一处理配置数据、历史时序数据与报警记录。
5.  **跨平台支持**：原生编译支持 Windows、Linux、macOS，无缝迁移。

### 1.4 项目范围与非目标
- 范围（In-Scope）：
  - 编辑器工程配置、设备与变量管理、画面编辑与发布。
  - 运行时高频数据采集、报警、趋势、权限与审计。
  - 脚本与调度、配方与报表、SurrealDB 存储与数据生命周期。
- 非目标（Out-of-Scope）：
  - 云端多租户平台与移动端 App。
  - 专业 3D/CAD 渲染与复杂工艺仿真。
  - 非工业协议（如家庭自动化 Zigbee/Z-Wave）。

## 2. 系统架构

### 2.1 双应用设计
系统由两个独立的可执行程序组成：
1.  **RScada Editor (编辑器)**：
    *   负责工程创建、设备点位配置、图形化场景编辑。
    *   提供所见即所得的设计环境。
    *   具备"一键发布"功能，将工程打包并自动启动 Runtime 进行加载。
    *   不提供登录功能；仅用于工程配置与发布，用户与权限信息在此阶段仅作为配置数据被编辑与保存。
2.  **RScada Runtime (运行时)**：
    *   负责加载发布后的工程文件。
    *   执行设备驱动通信、数据处理、报警逻辑。
    *   渲染监控画面，提供操作交互。
    *   支持无头模式 (Headless) 运行于服务器或嵌入式设备。
    *   打开工程后，根据工程配置决定是否需要登录；支持 4 种内置角色（Operator、Engineer、Administrator、Supervisor）。
    
### 2.4 工程发布模式
*   **发布 (Publish)** 是将设计态工程转换为运行态配置的关键步骤，必须包含**完整性校验**（如死链检查、脚本语法验证）。
*   系统支持两种发布模式，可通过工程配置指定：
    1.  **本地文件模式 (Local JSON)**：
        *   生成一个经过校验和优化的单一 JSON 文件 (e.g., `project.rscada.json`)。
        *   该文件包含所有运行时配置（设备、变量、画面、脚本等），不依赖外部数据库。
        *   **适用场景**：单机运行、嵌入式设备、离线环境。Runtime 可直接加载此文件启动。
    2.  **配置服务模式 (Config Server)**：
        *   将校验后的配置数据推送至中心化配置服务器 (如 SurrealDB 集群)。
        *   **适用场景**：分布式系统、云端部署、多客户端同步。Runtime 启动时从服务器拉取最新配置。


### 2.5 数据存储架构
*   **配置分层原则**：
    *   **策略配置 (Policy) - 在 Editor 中定义**：
        *   定义**“存什么”**：哪些变量需要历史记录、哪些报警需要持久化。
        *   定义**“怎么存”**：数据保留期限 (Retention Policy, e.g., 30天)、采样频率、降采样规则。
    *   **连接配置 (Connection) - 在 Runtime 环境中定义**：
        *   定义**“存哪里”**：具体的数据库连接串（URL, User, Pass）。
        *   **默认行为**：Editor 可预设默认连接（如嵌入式文件模式），Runtime 启动时可通过配置文件或环境变量覆盖（如指向生产环境的 SurrealDB 集群）。

*   **SurrealDB 集成**：
    *   **配置存储**：存储工程结构、设备表、变量表、画面元数据。
    *   **历史数据**：利用 SurrealDB 的时序特性存储历史趋势数据。
    *   **报警与日志**：持久化报警记录与操作日志。
*   **运行时存储模式（可配置）**：
    *   文件数据库模式：本地文件（嵌入式，适合单机/嵌入式设备）。
    *   服务模式：连接独立的 SurrealDB 服务（通过 `surrealdb://` 或 HTTP/WebSocket 端点，适合分布式/高可用部署）。

### 2.6 领域模型 (Domain Model - DDD)
基于领域驱动设计 (DDD)，系统核心领域概念定义如下：

#### 2.6.0 领域设计原则与概念说明
*   **界限上下文 (Bounded Contexts)**：
    *   **设计态 (Design Time)**：关注数据的结构、校验与持久化。此上下文中的对象（如 `DeviceConfig`）主要承担配置数据的载体角色。
    *   **运行态 (Run Time)**：关注数据的流转、状态变化与实时性。此上下文中的对象（如 `DeviceConnection`）包含行为逻辑（连接、轮询）。
*   **聚合根与生命周期 (Aggregates)**：
    *   **Device** 作为聚合根，管理其下属 **Tag** 的生命周期。删除设备意味着其下的变量也随之移除。
    *   **Project** 作为全局聚合根，确保跨设备、跨画面的引用完整性。
*   **实体 vs 值对象**：
    *   **Tag** 是**实体 (Entity)**：拥有唯一标识符，其属性（如报警阈值、当前值）会随时间变化，但 ID 保持不变。
    *   **TagValue** 是**值对象 (Value Object)**：它是不可变的快照，包含 `{value, timestamp, quality}`。一旦生成即不可修改，新的数据通过生成新的 TagValue 实例来表示。
*   **元数据与数据实例 (Metadata vs Instance)**：
    *   **RecipeGroup** 定义了配方的**结构**（Schema），类似于类（Class）。例如，“注塑参数”组包含温度、压力、时间三个变量定义。
    *   **RecipeRecord** 是配方的**具体数据**（Data），类似于实例（Instance）。例如，“生产瓶盖”的配方中，温度=200℃，压力=5MPa。

#### 2.6.1 采集上下文 (Acquisition Context)
*   **Device (Aggregate Root)**: 代表一个物理设备或连接实例。
    *   **Attributes**: `id`, `name`, `protocol_type` (e.g., ModbusTCP), `connection_config` (IP/Port), `polling_interval`, `enabled`.
    *   **Behavior**: `connect()`, `disconnect()`, `read_tags()`, `write_tag()`.
*   **Tag (Entity)**: 隶属于 Device 的原子数据点。
    *   **Attributes**: `id`, `address` (e.g., 40001), `data_type` (e.g., Int16, Float), `access_mode` (RO/RW), `scaling` (Raw/Eng), `deadband`.
*   **TagValue (Value Object)**: 变量的实时快照。
    *   **Attributes**: `value`, `timestamp`, `quality` (Good/Bad/Uncertain).

#### 2.6.2 配置上下文 (Configuration Context)
*   **Project (Aggregate Root)**: 工程配置的根容器。
    *   包含所有 Device, View, User, RecipeGroup 等全局配置的集合。
*   **SystemConfig (Entity)**: 全局系统参数与元数据。
    *   **Project Info**: `project_name`, `description`, `version`, `author`, `created_at`.
    *   **Runtime Policy**: `startup_view_id` (默认启动画面), `resolution` (设计基准分辨率), `fullscreen_mode` (是否全屏启动).
    *   **System Policy**: `db_connection_string` (默认数据库连接), `locale` (默认语言, e.g., zh-CN), `retention_policy` (历史数据/日志保留天数).


#### 2.6.3 报警上下文 (Alarming Context)
*   **AlarmRule (Aggregate Root)**: 定义报警触发的规则。
    *   **Attributes**: `tag_id`, `severity` (Info/Warning/Critical), `message`, `enabled`.
    *   **Entities**:
        *   **AlarmTrigger (触发器)**: 封装报警判断逻辑，将复杂的检测条件与规则本身解耦。
            *   *Attributes*: `type` (Limit/Bit/Dev), `operator` (>, <, =), `threshold`, `deadband` (死区), `delay_on/off` (防抖时间).
            *   *Logic*: 负责实时评估 Tag 值，输出 Boolean 触发信号。
            *   *Domain Logic Explained*:
                *   **防抖 (Debounce)**: 工业信号常伴随噪声。例如温度在 100℃ 阈值附近波动（99.9 <-> 100.1）。Trigger 内部维护状态机，只有当信号持续满足条件超过 `delay_on` 时间才触发，且恢复时需低于 `threshold - deadband` 才解除。
                *   **类型多态**:
                    *   `Limit`: 数值越限（如 温度 > 100）。
                    *   `Bit`: 开关量状态（如 运行状态 == false）。
                    *   `Dev`: 偏差报警（如 |设定值 - 反馈值| > 5）。
        *   **AlarmAction (联动动作)**: 报警状态改变时的副作用。
            *   *Attributes*: `phase` (Active/Ack/Clear), `action` (Notify/WriteTag), `target`.
*   **AlarmEvent (Entity)**: 报警发生的运行时实例。
    *   **Attributes**: `source`, `time_active`, `time_ack`, `time_cleared`, `status` (Active/Ack/RTN), `value_at_trigger`.

#### 2.6.4 可视化上下文 (Visualization Context)
*   **View (Aggregate Root)**: 代表一个监控画面（HMI Screen）。
    *   **Attributes**: `id`, `name`, `resolution`, `background_color`.
    *   **Entities**: `Widget` (组件实例).
*   **Widget (Entity)**: 画布上的可视化元素。
    *   **Attributes**: `type` (e.g., Gauge), `geometry` (x, y, w, h), `properties` (Map<String, Value>), `bindings` (Map<Prop, TagId>).
*   **SvgSymbol (Entity)**: 可复用的 SVG 图元定义。
    *   **Attributes**: `id`, `name`, `category`, `viewBox`, `preserveAspectRatio`, `default_style` (fill/stroke/opacity), `version`.
    *   **Relations**: 被 `Widget` 引用并可覆盖其属性与样式。
*   **SvgProperty (Value Object)**: SVG 属性项。
    *   **Attributes**: `key` (e.g., fill, transform), `value`, `type` (Color/Length/Number/String), `unit` (px/%/deg)。
*   **SvgBinding (Value Object)**: SVG 属性到变量的绑定映射。
    *   **Attributes**: `target_attr` (e.g., visibility, fill, rotate), `tag_id`, `mapping_expr` (线性/脚本映射), `deadband`。
*   **SvgAnimation (Entity)**: SVG 动画定义。
    *   **Attributes**: `kind` (SMIL/CSS), `target_attr`, `from`, `to`, `by`, `dur`, `repeatCount`, `easing`, `bind_tag_id` (可选)。
    *   **Behavior**: `start()`, `pause()`, `resume()`, `stop()`, `set_progress(p)`。
*   **SvgScriptPolicy (Value Object)**: SVG 脚本的安全与执行策略。
    *   **Attributes**: `enabled` (Bool), `sandbox` (Bool), `allowed_api` ([readTag, writeTag, emitEvent, setTimeout, clearTimeout]), `forbidden_api` ([eval, Function, XMLHttpRequest]), `timeout_ms`, `memory_limit_kb`, `network_access` (Bool, 默认 false)。
*   **SvgEvent (Value Object)**: SVG 交互事件到系统动作的映射。
    *   **Attributes**: `event_type` (click/mousedown/mouseup/hover), `action` (SetTag/Navigate/OpenDialog), `params` (Map)。
*   **Relations 与聚合**：
    *   `View` 聚合下的 `Widget` 可引用 `SvgSymbol`，并包含 `SvgProperty`、`SvgBinding`、`SvgAnimation` 与 `SvgEvent`。
    *   `Project` 维护 `SvgSymbol` 资源库作为共享元数据。

#### 2.6.5 安全上下文 (Security Context)
*   **User (Aggregate Root)**: 系统操作用户。
    *   **Attributes**: `username`, `password_hash`, `role`.
*   **Role (Value Object)**: 权限集合（Operator, Engineer, Admin, Supervisor）。

#### 2.6.6 业务上下文 (Business Context)
*   **RecipeGroup (Aggregate Root)**: 配方组（定义配方结构）。
    *   **Attributes**: `id`, `name`, `description`.
    *   **Entities**: `RecipeVariable` (定义参数项与目标 Tag 的映射).
*   **RecipeRecord (Entity)**: 具体配方实例（定义参数值）。
    *   **Attributes**: `id`, `group_id`, `name` (e.g., "Product A"), `values` (Map<VariableId, Value>).
*   **ReportTemplate (Aggregate Root)**: 报表模板定义。
*   **Script (Entity)**: 自动化逻辑脚本单元。

#### 2.6.7 设计时上下文 (Design Time Context - Editor Only)
*   **Workspace (Aggregate Root)**: 编辑器当前的工作环境状态。
    *   **Relationship**: **Workspace** 是 **Project** 的**宿主环境**。
        *   `Project` 包含持久化的业务数据（设备、画面）。
        *   `Workspace` 包含易失性的编辑状态（选中项、剪贴板、撤销栈）。
        *   一个 Workspace 在同一时刻只能加载一个 Project（`active_project_id`）。
    *   **Attributes**: `active_project_id`, `modified_flag`, `current_view_selection`.
    *   **Entities**: `CommandStack` (用于撤销/重做), `Clipboard` (剪贴板).
*   **BuildArtifact (Entity)**: 工程发布的产物。
    *   **Attributes**: `version`, `build_time`, `checksum`, `content_path`.

#### 2.6.8 运行时上下文 (Run Time Context - Runtime Only)
*   **RuntimeNode (Aggregate Root)**: 运行时实例的状态。
    *   **Attributes**: `node_id`, `start_time`, `uptime`, `version`.
    *   **Value Objects**: `SystemHealth` (CPU/Mem/Disk usage).
*   **Session (Aggregate Root)**: 活跃的用户登录会话。
    *   **Attributes**: `session_id`, `user_id`, `login_time`, `expiry_time`, `client_ip`.
*   **DataSubscription (Entity)**: 前端 UI 或 API 对数据的实时订阅关系。
    *   **Attributes**: `sub_id`, `client_id`, `tag_ids`, `update_rate`.

#### 2.6.9 领域模型图（Mermaid）
```mermaid
classDiagram
class Project { +id +name }
class Device { +id +name +protocol +config }
class Tag { +id +address +type +access }
class TagValue { +value +timestamp +quality }
class View { +id +name +resolution }
class Widget { +type +geometry +properties }
class AlarmRule { +condition +threshold +severity }
class AlarmEvent { +status +timeActive +timeAck +timeCleared }
class User { +username +role }
class Session { +sessionId +loginTime +expiry }
class RecipeGroup { +id +name }
class RecipeRecord { +id +name +values }
class Script { +lang +entrypoint }
class RuntimeNode { +nodeId +uptime }

Project o-- Device
Device o-- Tag
Tag --> TagValue : snapshot
Project o-- View
View o-- Widget
AlarmRule --> AlarmEvent
User --> Session
RuntimeNode o-- Session
Script --> Tag : read/write
Project o-- RecipeGroup
RecipeGroup o-- RecipeRecord
Project o-- User
```

## 3. 功能需求

### 3.1 RScada Editor (编辑器)
#### 3.1.1 工程管理
*   创建/打开/保存工程。
*   工程版本管理。
*   **一键发布**：将当前工程编译/打包为运行时可读取的格式，并调用 Runtime 程序立即运行。
*   启动流程：启动后进入 Dashboard，显示最近工程列表；支持新建工程或打开历史工程后进入项目编辑器界面。

#### 3.1.2 驱动与变量配置 (Driver & Tag Configuration)
*   **I/O 设备管理 (I/O Device Management)**：添加/编辑/删除设备驱动实例。
    *   **支持协议**：Modbus (RTU/TCP), Siemens S7, OPC UA, MQTT, BACnet/IP, Ethernet/IP, Beckhoff ADS, ODBC (SQL), WebAPI.
    *   **通信策略**：支持按设备设置轮询间隔 (Polling Interval)、超时时间 (Timeout)、重试次数 (Retry Count)。
*   **变量定义 (Tag Definition)**：
    *   基本属性：变量地址 (Address)、数据类型 (Data Type)、读写权限 (R/W)。
    *   **数值处理 (Signal Conditioning)**：支持线性变换 (Scaling, e.g., raw 0-4095 -> eng 0-100)、开方、死区 (Deadband) 设置。
    *   **历史归档 (Historian)**：设置历史数据存储策略（变化存储/周期存储、死区过滤）。
*   **在线变量浏览 (Online Tag Browsing)**：支持从设备导入变量（如 OPC UA 浏览、Allen-Bradley Tags）。

#### 3.1.3 HMI 画面组态 (HMI Configuration)
*   **组态画布 (Canvas)**：所见即所得 (WYSIWYG) 的可视化编辑环境，支持无限缩放、智能吸附、对齐辅助线及图层 (Layer) 管理。
*   **图元库 (Symbol Library)**：
    *   **标准控件 (Standard Controls)**：静态文本、命令按钮、数值输入/显示域、矢量图形容器。
    *   **工业图元 (Industrial Symbols)**：预置符合 ISA-5.5/101 标准的电机、泵阀、管道、储罐等矢量组件 (SVG)。
    *   **数据可视化 (Data Visualization)**：实时趋势控件 (Real-time Trend)、历史曲线控件 (Historical Trend)、报警摘要视图。
*   **对象属性 (Object Properties)**：精确配置图元的几何尺寸、外观样式、边框及组件特有属性。
*   **变量绑定与动画 (Tag Binding & Animations)**：
    *   **属性动画 (Property Animation)**：将图元属性（如填充色、旋转角度、坐标、可见性）动态映射至变量 (Tag)。
    *   **跨设备聚合 (Cross-Device Aggregation)**：支持单一图元订阅跨设备、跨协议的多个变量，实现系统级的数据融合展示。
    *   **交互动作 (Events & Actions)**：配置点击 (OnClick)、按下/释放等事件，触发置位 (SetTag)、画面跳转 (Navigate)、弹窗 (OpenDialog) 等标准动作。
*   **客户端脚本 (Client Scripting)**：支持嵌入式逻辑脚本JS），用于处理复杂的界面交互与数据预处理。

#### 3.1.4 报警与动态属性配置 (Alarm & Dynamic Configuration)
*   设备级与变量级报警规则配置（阈值、延迟、确认逻辑）。
*   几何布局与动态属性配置（运动、变色、显隐、旋转等，与变量值绑定）。

#### 3.1.5 用户与权限配置 (User & Security Configuration)
*   在工程中配置用户列表与角色（Operator/Engineer/Administrator/Supervisor）。
*   配置角色权限范围（画面可见性、操作限制、报警确认权限等）。
*   Editor 不进行登录，无实际使用的用户信息。

#### 3.1.6 发布与部署 (Publish & Deploy)
*   遵循 2.4 工程发布模式并执行完整性校验（死链检查、脚本语法验证）。
*   支持两种发布模式（通过工程配置指定）：
    1.  本地文件模式 (Local JSON)：生成经过校验与优化的 `project.rscada.json`，包含全部运行态配置，适用于单机/嵌入式/离线环境，Runtime 可直接加载启动。
    2.  配置服务模式 (Config Server)：将校验后的配置数据推送至中心化配置服务（如 SurrealDB 集群），适用于分布式/云端/多客户端同步环境，Runtime 启动时拉取最新配置。


#### 3.1.7 SVG 图元库（SVG Symbol Library）
- 内置 SVG Widget 图元，作为工业图形来源，支持分类管理与扩展导入。
- 工具箱与布局：分类呈现并支持折叠/展开；6 列网格、约 40px 行高；悬停显示名称提示；图标统一白色，适配深色主题。
- 画布与默认样式：画布背景深色（`#252526`）且边框白色；新增组件默认白色；选中项与层级窗口深色主题统一。
- 属性与数据绑定：在属性面板编辑几何、文本、颜色；将 SVG 导出变量映射为属性项；支持与设备变量绑定与属性动画（可见性、颜色、旋转、坐标等）；事件动作（点击、按下/释放）触发置位、画面跳转、弹窗等。
- SVG 属性支持：核心元素 `<rect>`、`<circle>`、`<ellipse>`、`<path>`、`<line>`、`<polyline>`、`<polygon>`、`<g>`、`<text>`、`<image>`、`<symbol>`、`<use>`、`<defs>`；核心属性 `id`、`class`、`x/y`、`cx/cy`、`r`、`rx/ry`、`d`、`width/height`、`viewBox`、`preserveAspectRatio`、`transform`（translate/scale/rotate/skew/matrix）、`fill`、`stroke`、`stroke-width`、`opacity`、`display`、`visibility`、`pointer-events`、`filter`、`clipPath`、`mask`、`style`、`data-*`。
- SVG 脚本支持：解析 `<script>` 与元素 `on*` 事件属性；编辑器进行语法与安全检查；运行时执行采用沙箱模型，禁用 `eval/Function/XMLHttpRequest` 与外部网络访问，仅开放白名单 API（变量读写、事件触发、定时器）。
- SVG 动画支持：支持 SMIL `<animate>`、`<animateTransform>`、`<set>` 与 CSS 关键帧；动画参数可与变量绑定；提供触发/暂停/恢复控制与时间线进度查询。
- 资源管理：支持导入自定义 SVG 图元，提供分类与命名规范；资源去重与优化（图标尺寸、缓存）。
- 性能与体验：工具箱大列表虚拟化；拖拽与渲染流畅；画布缩放手势平滑。
- 持久化策略：编辑器交互与属性修改写入内存模型，并持久化至工程的配置存储；具体存储策略见 2.5。
- 验收标准：
  - Given 工具箱分类较多 When 点击分类标题 Then 正确折叠/展开并保持状态
  - Given 新增图元 When 放置于画布 Then 默认白色且在深色背景清晰可见
  - Given 绑定变量至可见性 When 变量值变化 Then 组件显隐按规则变化
  - Given 配置事件为点击跳转 When 点击组件 Then 正确导航至目标画面
  - Given 修改属性并保存 When 重新打开工程 Then 属性变更已持久化
  - Given 含 `<animateTransform>` 的 SVG When 运行 Then 旋转动画按设定播放且可暂停/恢复
  - Given 含 `<script>` 的 SVG 点击事件 When 触发 Then 在沙箱中执行并能读写变量
  - Given SVG 引用外部 http 资源 When 导入 Then 提示风险并阻止或转为本地/Data URI
  - Given 设置 `viewBox` 与 `preserveAspectRatio` When 不同分辨率显示 Then 几何比例一致
  - Given 将变量绑定至 `fill` 属性 When 变量变化 Then 填充颜色按映射变化

#### 3.1.8 脚本与逻辑引擎 (Scripting & Logic)
- **服务端脚本**：支持在 Runtime 后端执行的脚本（Rust/Rhai/Lua/Python），用于复杂的逻辑控制、数据处理和设备联动。
  - 触发方式：变量值变化、定时触发（Scheduler）、系统启动/停止、报警触发。
  - 能力范围：读写变量、数据库访问、发送 HTTP 请求、执行系统命令。
- **衍生变量 (Derived Tags)**：支持定义虚拟变量，其值由其他变量通过数学公式或脚本实时计算得出。
- **全局调度器 (Scheduler)**：
  - 基于 Cron 表达式或时间间隔定义的定时任务。
  - 用途：定时报表生成、设备轮询策略调整、特定时间段的控制逻辑。

#### 3.1.9 报表与配方 (Reporting & Recipes)
- **报表系统**：
  - 支持设计 PDF/Excel 报表模板。
  - 数据源：历史趋势数据、报警记录、操作日志。
  - 触发：定时生成、事件触发、手动生成。
- **配方管理 (Recipes)**：
  - 管理一组相关的机器参数（如不同产品的加工参数）。
  - 功能：配方创建、编辑、版本管理、下载到设备（批量写值）、从设备上传。

#### 3.1.10 通知与集成 (Notification & Integration)
- **多通道通知**：支持 Email、SMS、Webhook (钉钉/企业微信/Slack)、MQTT 推送报警信息。
- **第三方集成**：
  - **ODBC/SQL Bridge**：支持与其他关系型数据库（MySQL, PostgreSQL, SQL Server）交换数据，便于与 ERP/MES 系统集成。
  - **REST API**：提供完善的北向接口，供外部系统查询实时/历史数据。

### 3.2 运行环境 (RScada Runtime)
#### 3.2.1 核心引擎
*   **工程加载器 (Project Loader)**：解析发布的工程文件，构建内存模型。
*   **通信引擎**：多线程异步驱动，执行数据采集与指令下发。
*   **实时数据库 (In-Memory)**：维护当前变量值、质量与时间戳，支持毫秒级更新。
*   **计算引擎**：实时处理衍生变量 (Derived Tags) 和脚本逻辑。
*   **调度引擎**：精准执行定时任务。
*   **数据持久化存储**：根据工程配置选择本地文件 SurrealDB（`project.surrealdb`）或连接独立 SurrealDB 服务进行历史与报警数据写入。

#### 3.2.2 监控功能
*   **画面渲染引擎 (Rendering Engine)**：高性能渲染发布的画面，支持动画与交互。
*   **实时监视**：显示实时数据，响应用户操作。
*   **报警管理 (Alarm Management)**：
    *   实时报警检测（阈值、状态）。
    *   **报警策略**：支持报警抑制、报警搁置 (Shelving)、报警升级。
    *   **通知推送**：集成通知服务发送报警。
    *   报警历史记录 (写入 SurrealDB)。
*   **趋势曲线**：查询 SurrealDB 历史数据并绘制曲线。

#### 3.2.3 启动与登录流程
*   启动后进入 Dashboard，显示最近工程列表，或打开新的工程包。
*   选择工程后，根据工程配置决定是否需要登录；若需要则提示用户登录，登录成功后进入监视主界面；若不需要则直接进入监视主界面。
*   支持在当前工程会话中切换用户（会触发权限重载与界面显隐更新）。

#### 3.2.4 设置与设备加载
*   “设置”界面加载工程配置的设备列表、设备参数与属性表。
*   支持在线修改部分运行参数（基于角色权限控制）。

### 3.3 连接性 (Connectivity)
支持以下协议（参考 FUXA 及主流 SCADA）：
- **Modbus**：RTU (串口) / TCP / ASCII
- **Siemens S7**：S7-300/400/1200/1500 (通过 ISO-on-TCP)
- **OPC UA**：Client 模式 (支持订阅与浏览)
- **MQTT**：支持作为 Client 订阅/发布，支持 Sparkplug B 规范
- **BACnet/IP**：楼宇自动化协议支持
- **Ethernet/IP**：Allen-Bradley PLC (Logix 系列)
- **Beckhoff ADS**：TwinCAT 系统集成
- **ODBC / SQL**：连接外部数据库 (MySQL, SQL Server, Oracle) 进行数据交换
- **HTTP/WebAPI**：对外提供数据读写接口 (RESTful JSON)，支持第三方系统集成。

### 3.4 安全与权限管理
#### 3.4.1 用户认证
- Runtime 打开工程后，按工程配置要求进行登录（支持自动登录配置）；Editor 不提供登录。
 - 支持本地账户数据库。

#### 3.4.2 角色访问控制 (RBAC)
参考 Role.md 定义，Runtime 支持以下预置角色：
1. **操作员 (Operator)**：
    - 职责：实时监控，执行常规启停/复位。
    - 权限：查看画面，操作指定控件，确认报警。禁止修改配置。
2. **工程师 (Engineer)**：
    - 职责：维护系统，调试逻辑。
    - 权限：包含操作员权限，允许修改运行时参数（如 PID），强制 I/O，查看诊断信息。
3. **管理员 (Administrator)**：
    - 职责：账户管理，系统配置。
    - 权限：用户增删改查，网络配置，备份恢复，系统升级。无直接控制权（需切换角色）。
4. **管理人员 (Supervisor)**：
    - 职责：生产调度，报表查看。
    - 权限：查看所有数据与报表，审批关键操作。无直接控制权。

#### 3.4.3 审计追踪与合规 (Audit Trail & Compliance)
- **FDA 21 CFR Part 11 合规支持**：
  - **不可篡改记录**：所有关键操作记录包含校验和，防止后台篡改。
  - **完整记录**：记录操作前的值 (Old Value) 和操作后的值 (New Value)，以及操作原因（如有）。
  - **电子签名**：关键操作（如修改配方、确认报警）支持强制二次认证（电子签名）。
- **查询与导出**：支持按时间、用户、操作类型筛选日志，并导出为 PDF/CSV（防篡改格式）。

## 4. 非功能需求 (Non-Functional Requirements)

### 4.1 性能 (Performance)
- **启动时间 (Startup Time)**：Runtime 工程加载与初始化 < 3秒。
- **数据采集周期 (Polling Cycle)**：支持最小 100ms 级数据采集周期，并在高负载下保持稳定。
- **画面刷新率 (Refresh Rate)**：HMI 画面渲染保持 60fps，保证动画流畅度。
- **并发吞吐 (Throughput)**：SurrealDB 支持每秒数千点的高并发写入与查询。
- **系统延迟 (Latency)**：从数据采集到界面更新延迟 < 200ms。

### 4.2 跨平台兼容性 (Cross-Platform Compatibility)
- **运行环境 (Runtime Environment)**：支持 Windows 10/11, macOS, Linux (Ubuntu/Debian/CentOS)。
- **硬件架构 (Hardware Architecture)**：x86_64 (工控机/服务器), ARM64 (边缘网关/树莓派)。

### 4.3 可靠性与高可用 (Reliability & High Availability)
- **服务守护 (Service Daemon)**：Runtime 作为系统服务运行，支持崩溃自动重启 (Auto-restart)。
- **链路冗余 (Link Redundancy)**：支持双网口/双链路自动切换与断线自动重连。
- **断点续传 (Data Buffering)**：网络中断期间本地缓存数据，恢复后自动上传 (Store & Forward)。
- **系统日志 (System Logging)**：完善的分级日志记录（运行状态、异常堆栈、用户操作）。

### 4.4 安全性 (Security)
- **访问控制 (Access Control)**：基于 RBAC 的用户权限管理，支持密码复杂度策略与账户锁定机制。
- **数据安全 (Data Security)**：用户凭据加密存储 (Salted Hash)；历史数据与审计日志防篡改校验。
- **通信加密 (Transport Security)**：Runtime 与外部服务通信支持 TLS 1.2/1.3 加密；本地 IPC 访问控制。
- **合规性 (Compliance)**：关键操作支持电子签名 (Electronic Signature)，满足 FDA 21 CFR Part 11 要求。

### 4.5 易用性 (Usability)
- **UI 主题 (Theming)**：支持深色/浅色工业主题切换，符合 WCAG 对比度标准。
- **国际化 (I18n)**：支持多语言切换（中/英），文本资源外部化管理。

#### 4.5.1 国际化 (I18n) 详细说明
- 目标与范围：编辑器与运行时均支持 `zh-CN` 与 `en-US` 切换，覆盖页面标题、菜单、按钮、表格列名、状态栏与提示信息。
- 资源组织：采用键值对语言包，键以模块前缀组织，例如 `page.devices.title`、`menu.file.open`、`status.ready`，编辑器与运行时共享通用术语表。
- 切换与持久化：编辑器提供即时切换入口并立刻生效；运行时由 `SystemConfig.locale` 或登录选择决定；编辑器侧保存用户偏好以便重启后沿用。
- 回退策略：缺失翻译回退至默认语言，同时记录缺失键以便补齐与治理。
- 格式化：提供数字与日期格式化能力，遵循所选语言区域的格式规范（千分位、小数点、日期/时间显示）。
- 术语统一：核心术语如 Device、Tag、View、Widget、Alarm、User、Page 等在语言包中统一维护，避免跨模块不一致。
- 可扩展性：语言包按编辑器/运行时/通用拆分，便于增量维护与第三方语言扩展。
- **人机交互 (HMI Interaction)**：支持触摸屏手势、键盘快捷键，焦点清晰，组件状态（正常/报警/离线）视觉区分明显。

#### 4.5.2 国际化技术方案与架构
- 架构分层
  - 接口层：UI 组件通过 `I18nService.t(key, params)` 获取文本；切换语言触发 UI 刷新。
  - 应用层：维护当前 `Locale` 状态与用户偏好；运行时从 `SystemConfig.locale` 初始化。
  - 领域层：`I18nService`、`ResourceBundle`、`TranslationKey` 值对象；实现键查找、占位符替换与区域格式化。
  - 基础设施层：`LanguageRepoFs` 负责本地语言包加载；`LanguageRepoService`（可选）负责远端配置服务拉取与缓存。
- 关键设计决策
  - 单一键空间与模块化前缀，避免重复键；统一术语在通用语言包维护。
  - 热加载与回退：语言切换支持热加载；缺失键回退默认语言并记录缺失键。
  - 缓存策略：语言包按 `Locale` 缓存于内存，支持按需失效与重载。
  - 格式化：数字/日期格式化由 `I18nService` 提供统一入口，避免分散实现。
- 上下文与集成
  - Editor：菜单/状态栏/页面标题/表格列名/按钮文本均通过 `I18nService` 渲染；用户选择语言持久化为本地偏好。
  - Runtime：依据 `SystemConfig.locale` 设置语言；登录选择可覆盖；运行时日志记录缺失键。
  - 配置：`SystemConfig.locale` 字段用于运行时默认语言；工程发布时包含语言包校验（缺失键报告）。
- 数据存储
  - 语言包：`json`/`toml` 键值文件，示例结构：`{"page.devices.title":"设备","page.devices.title@en-US":"Devices"}`；亦可分文件按 `locale` 存储。
  - 文件组织：`/i18n/editor/{locale}.json`、`/i18n/runtime/{locale}.json`、`/i18n/common/{locale}.json`。
- 非功能性要求
  - 性能：语言包加载 <50ms；查找与格式化 O(1)；切换语言刷新 UI 不阻塞主线程。
  - 安全：语言包不包含可执行脚本；远端拉取采用 TLS；校验文件签名（可选）。
  - 可靠性：缺失键与解析错误写入日志并统计；提供治理报告。
- 测试策略
  - 单元测试：键查找、占位符替换、回退逻辑、数字/日期格式化。
  - 快照测试：页面在不同语言下的文案快照比对。
  - 构建校验：扫描硬编码字符串与语言包缺失键并告警。

```mermaid
flowchart TD
    Editor --> I18nService
    Runtime --> I18nService
    I18nService --> LanguageRepoFs
    I18nService --> LanguageRepoService
    LanguageRepoService --> ConfigServer
```

```mermaid
classDiagram
class Locale { +code }
class TranslationKey { +module +name }
class ResourceBundle { +locale +entries: Map }
class I18nService { +t(key,params) +format_number(n) +format_date(dt) }
Locale <.. ResourceBundle
ResourceBundle <.. I18nService
TranslationKey <.. I18nService
```

### 4.6 可维护性 (Maintainability)
- **配置治理 (Configuration Management)**：工程文件 Schema 版本化，支持向后兼容与平滑升级。
- **模块化架构 (Modular Architecture)**：驱动、运行时、UI 渲染引擎解耦，支持插件化扩展。
- **诊断工具 (Diagnostics)**：提供内置的通信报文监视器、变量质量监视器与性能分析工具。

## 5. 开发计划 (Development Roadmap)

### 5.1 阶段一：原型与核心架构 (MVP) - *已完成*
- **目标**：实现从“组态”到“运行”的最小闭环 (Engineering to Runtime Loop)。
- **核心任务**：
    - 搭建 Rust 工作空间，建立 Editor (组态环境) 和 Runtime (运行环境) 核心架构。
    - 实现基础 Modbus TCP 驱动通信。
    - 集成 Slint UI 框架，实现基础 HMI 控件渲染。
    - 引入 SurrealDB，实现工程配置的持久化。
    - 验证闭环：在组态环境添加按钮，发布后在运行环境响应点击事件。

### 5.2 阶段二：SCADA 核心功能完善 (Core SCADA Functions) - *进行中*
- **目标**：对标 FUXA，构建完整的工业 SCADA 功能集。
- **核心任务**：
    - **图元库扩展**：集成工业 SVG 图元库，实现标准控件与工业符号。
    - **变量系统增强**：完善变量绑定、数据类型转换与模拟量处理。
    - **协议扩展**：增加 Siemens S7, MQTT, OPC UA Client 支持。
    - **报警与历史**：实现报警管理 (检测/确认/记录) 与历史趋势曲线功能。

### 5.3 阶段三：高级特性与生态扩展 (Advanced Features & Ecosystem) - *规划中*
- **目标**：增强系统连接性、智能化与合规性。
- **核心任务**：
    - **脚本引擎**：集成 Rhai/Python/Lua 脚本引擎，支持服务端逻辑与边缘计算。
    - **报表与配方**：实现 PDF/Excel 报表生成与配方管理 (Recipe Management)。
    - **审计与合规**：完善 FDA 21 CFR Part 11 支持，实现电子签名与审计追踪。
    - **插件系统**：开放 Rust SDK，支持用户开发自定义驱动与图元。

---

*文档版本：v3.2*
*更新日期：2026-01-04*

## 6. 验收标准与测试用例 (Acceptance Criteria & Test Cases)

- **组态-运行闭环 (Engineering-Runtime Loop)**
  - **Given** 已创建含设备与视图的工程
  - **When** 在组态环境 (Editor) 执行发布并启动运行环境 (Runtime)
  - **Then** Runtime 成功加载工程，显示设备在线状态与基本视图

- **运行时登录与权限 (Runtime Login & RBAC)**
  - **Given** 工程要求登录且存在用户 `operator`
  - **When** 在登录界面输入合法凭据
  - **Then** 成功进入主界面，仅可执行允许的操作，受 RBAC 限制

- **驱动通信与数据采集 (Driver Communication & Data Acquisition)**
  - **Given** 新增 Modbus TCP 设备并配置地址
  - **When** Runtime 连接并开始采集
  - **Then** 变量 (Tag) 每 100ms 更新，质量 (Quality) 为 Good，错误重试符合策略

- **变量绑定与动态展示 (Tag Binding & Dynamic Display)**
  - **Given** 通过 OPC UA 导入变量并绑定图元 (Symbol) 文本
  - **When** 数据变化
  - **Then** 图元文本实时显示最新值，符合死区 (Deadband) 与线性变换 (Scaling) 设置

- **报警管理与确认 (Alarm Management & Acknowledgment)**
  - **Given** 定义高高限 (HiHi) 报警规则
  - **When** 值超过阈值并满足延迟时间
  - **Then** 产生 Active 报警；**When** 电子签名确认
  - **Then** 状态变为 Ack，审计记录包含 Old/New/Reason 与校验和

- **历史趋势分析 (Historical Trend Analysis)**
  - **Given** 历史数据写入 SurrealDB
  - **When** 在趋势控件查询过去 24 小时数据
  - **Then** 返回曲线，采样与降采样策略正确应用

- **配方管理 (Recipe Management)**
  - **Given** 创建配方并包含若干目标变量与值
  - **When** 应用配方到设备
  - **Then** 批量写值成功并记录操作日志与失败重试

- **脚本调度与执行 (Script Scheduling & Execution)**
  - **Given** 创建 Cron 任务触发 Python/Lua 脚本
  - **When** 到达触发时间
  - **Then** 脚本执行读写变量与外部请求，结果记录日志

- **数据生命周期管理 (Data Lifecycle Management)**
  - **Given** 设置变量历史保留 30 天
  - **When** 超出保留期限
  - **Then** 历史数据自动归档/删除，系统负载稳定

- **国际化 (I18n)**
  - **Given** 默认语言未配置或设为 `zh-CN`
  - **When** 打开编辑器或运行时
  - **Then** 所有页面显示中文且数字/日期格式符合中文区域

  - **Given** 编辑器当前为中文
  - **When** 在菜单中切换语言为英文
  - **Then** 当前页面所有文案即时刷新为英文且不影响页面状态与选中项

  - **Given** `SystemConfig.locale=en-US`
  - **When** 启动运行时并加载工程
  - **Then** 所有运行时页面显示英文且数字/日期格式符合英文区域

  - **Given** 英文语言包缺少键 `page.views.add_button`
  - **When** 切换到英文并打开视图页面
  - **Then** 该按钮显示为中文默认文案，同时在日志中记录缺失键

  - **Given** Dashboard 显示设备与变量数量
  - **When** 切换语言并且数量变化
  - **Then** 文案占位符正确替换，数字格式符合区域惯例（如 "Devices: 12 / Tags: 48"）

  - **Given** 用户在编辑器选择英文
  - **When** 关闭并重新打开编辑器
  - **Then** 编辑器默认语言为英文并沿用之前选择
