# RScada 技术架构设计文档

## 1. 项目概述与业务目标
- 目标：基于 Rust 与 DDD 打造可扩展、可靠的桌面 SCADA/HMI 系统，支持编辑-发布-运行闭环，满足工业现场的实时监控、报警、历史与脚本逻辑需求。
- 业务范围：
  - 编辑器：工程配置、设备与变量管理、画面组态、发布。
  - 运行时：加载配置、驱动采集、报警处理、渲染监控界面、数据持久化。
  - 数据存储：SurrealDB（本地文件或服务端）统一配置与历史。

## 2. 架构原则与约束
- DDD 原则：
  - 分层架构：接口层、应用层、领域层、基础设施层，遵循依赖倒置。
  - 聚合明确：`Project` 作为全局聚合根；`Device/Tag`、`View/Widget`、`AlarmRule` 等聚合清晰。
  - 值对象不可变；领域事件驱动应用流程。
- 设计约束：
  - 双应用架构（Editor/Runtime）隔离；发布为唯一真源（Single Source of Truth）。
  - 运行时仅选择一个存储后端（文件或服务），避免双写与一致性问题。
  - Slint 对 SVG 的直接支持有限，需通过自研 SVG 解析与渲染适配层实现 PRD 要求（属性、脚本、动画）。
- 安全与合规：
  - 脚本沙箱、白名单 API、资源限制（超时/内存），禁止网络访问与危险 API。
  - 发布完整性校验（死链检查、脚本语法验证）作为强制步骤。

## 3. 系统架构视图

### 3.1 系统上下文图
```mermaid
flowchart LR
  Engineer[Engineer\n编辑器] -->|发布| Publisher
  Publisher -->|Local JSON| Artifact[project.rscada.json]
  Publisher -->|Config Server| SurrealDB[(SurrealDB Cluster)]

  Runtime[Runtime\n运行时] --> Loader[RuntimeLoadService]
  Loader -->|本地| Artifact
  Loader -->|服务| SurrealDB
  Loader --> Project[Project\n内存模型]
  Project --> Auth{是否需要登录?}
  Auth -->|是| Login[登录]
  Auth -->|否| Start[进入监控]
  Login --> Start
  Start --> Drivers

  Operators[Operators\n操作员] --> Login
  Operators --> Start
```

### 3.2 容器图
```mermaid
flowchart TB
  subgraph App[RScada Applications]
    Editor[[RScada Editor]]
    Runtime[[RScada Runtime]]
  end
  subgraph Core[rscada-core]
    Domain[Domain Model & Services]
    Infra[Infrastructure Ports/Adapters]
  end
  Drivers[[rscada-drivers]]
  DB[(SurrealDB Embedded/Server)]

  Editor --> Domain
  Runtime --> Domain
  Runtime --> Drivers
  Domain --> Infra
  Infra --> DB
```

### 3.3 部署视图
- 单机/嵌入式：Editor + Runtime 在同一主机；`Artifact` 本地加载；SurrealDB 以嵌入式文件运行。
- 分布式/云端：Editor 本地/CI 发布到 SurrealDB 集群；Runtime 节点从服务端拉取配置；历史与报警写入服务端。

## 4. 领域模型设计（对齐 PRD 2.6）
- 4.1 领域上下文映射
  - 采集上下文 (Acquisition)：设备与变量的连接、读写与快照
  - 配置上下文 (Configuration)：工程、系统参数与运行策略
  - 报警上下文 (Alarming)：规则、触发器、联动动作与事件实例
  - 可视化上下文 (Visualization)：视图、组件与 SVG 资源及交互
  - 安全上下文 (Security)：用户与角色权限（运行态登录）
  - 业务上下文 (Business)：配方、报表与脚本单元
  - 设计时上下文 (Design Time)：工作空间与发布产物
  - 运行时上下文 (Run Time)：节点状态、会话与数据订阅

- 4.2 采集上下文 (Acquisition Context)
  - Device (Aggregate Root)：`id` `name` `protocol_type` `connection_config` `polling_interval` `enabled`；行为：`connect` `disconnect` `read_tags` `write_tag`
  - Tag (Entity)：`id` `address` `data_type` `access_mode` `scaling` `deadband`
  - TagValue (Value Object)：`value` `timestamp` `quality`

- 4.3 配置上下文 (Configuration Context)
  - Project (Aggregate Root)：承载全局配置集合（Device/View/User/RecipeGroup）
  - SystemConfig (Entity)：`project_name` `description` `version` `author` `created_at`；`startup_view_id` `resolution` `fullscreen_mode`；`db_connection_string` `locale` `retention_policy`

- 4.4 报警上下文 (Alarming Context)
  - AlarmRule (Aggregate Root)：`tag_id` `severity` `message` `enabled`
  - AlarmTrigger (Entity)：`type`(Limit/Bit/Dev) `operator` `threshold` `deadband` `delay_on/off`；逻辑：去抖与类型多态
  - AlarmAction (Entity)：`phase`(Active/Ack/Clear) `action`(Notify/WriteTag) `target`
  - AlarmEvent (Entity)：`source` `time_active` `time_ack` `time_cleared` `status` `value_at_trigger`

- 4.5 可视化上下文 (Visualization Context)
  - View (Aggregate Root)：`id` `name` `resolution` `background_color`
  - Widget (Entity)：`type` `geometry`(x,y,w,h) `properties` `bindings`
  - SvgSymbol (Entity)：`id` `name` `category` `viewBox` `preserveAspectRatio` `default_style` `version`
  - SvgProperty (Value Object)：`key` `value` `type` `unit`
  - SvgBinding (Value Object)：`target_attr` `tag_id` `mapping_expr` `deadband`
  - SvgAnimation (Entity)：`kind`(SMIL/CSS) `target_attr` `from` `to` `by` `dur` `repeatCount` `easing` `bind_tag_id`；行为：`start` `pause` `resume` `stop` `set_progress`
  - SvgScriptPolicy (Value Object)：`enabled` `sandbox` `allowed_api` `forbidden_api` `timeout_ms` `memory_limit_kb` `network_access=false`
  - SvgEvent (Value Object)：`event_type` `action` `params`
  - Relations：`View` 聚合下的 `Widget` 可引用 `SvgSymbol`，并包含 `SvgProperty`/`SvgBinding`/`SvgAnimation`/`SvgEvent`；`Project` 维护共享 `SvgSymbol` 资源库

- 4.6 安全上下文 (Security Context)
  - User (Aggregate Root)：`username` `password_hash` `role`
  - Role (Value Object)：权限集合（Operator/Engineer/Admin/Supervisor）

- 4.7 业务上下文 (Business Context)
  - RecipeGroup (Aggregate Root)：`id` `name` `description`；`RecipeVariable` 定义参数项与目标 Tag 映射
  - RecipeRecord (Entity)：`id` `group_id` `name` `values`
  - ReportTemplate (Aggregate Root)：报表模板定义
  - Script (Entity)：自动化逻辑脚本单元

- 4.8 设计时上下文 (Design Time Context)
  - Workspace (Aggregate Root)：`active_project_id` `modified_flag` `current_view_selection`；实体：`CommandStack` `Clipboard`
  - BuildArtifact (Entity)：`version` `build_time` `checksum` `content_path`

- 4.9 运行时上下文 (Run Time Context)
  - RuntimeNode (Aggregate Root)：`node_id` `start_time` `uptime` `version`；值对象：`SystemHealth`
  - Session (Aggregate Root)：`session_id` `user_id` `login_time` `expiry_time` `client_ip`
  - DataSubscription (Entity)：`sub_id` `client_id` `tag_ids` `update_rate`

- 4.10 领域服务与应用服务
  - PublishService（应用层）：生成 Local JSON 或推送 Config Server，集成完整性校验
  - RuntimeLoadService（应用层）：解析本地/服务配置并构建 `Project` 内存模型，触发登录策略
  - SvgRenderService（领域/基础设施协作）：解析渲染 SVG 子集，驱动动画与数据绑定
  - AuthService（应用层）：依据 `SystemConfig` 的策略判断是否登录并初始化会话与权限

- 4.11 领域模型图（Mermaid）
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

## 5. 关键设计决策
- 发布模式（PRD 2.4）：
  - Local JSON：生成 `project.rscada.json`，包含设备、变量、视图、脚本与动画配置。
  - Config Server：校验通过后推送至 SurrealDB 集群；Runtime 启动时拉取最新配置。
- 存储策略（PRD 2.5）：
  - `Policy` 在 Editor 定义“存什么/怎么存”；`Connection` 在 Runtime 定义“存哪里”。
  - 运行时选择单一后端（文件或服务）；是否生成 SurrealDB 文件由 Runtime 的策略决定。
- SVG 支持策略（Slint 限制下）：
  - 渲染子集：支持核心元素与属性（rect/circle/ellipse/path/line/polyline/polygon/g/text/image/symbol/use/defs；id/class/x/y/cx/cy/r/rx/ry/d/width/height/viewBox/preserveAspectRatio/transform/fill/stroke/stroke-width/opacity/display/visibility/pointer-events/filter/clipPath/mask/style/data-*）。
  - 解析层：使用 `xmltree` 解析 SVG，映射为领域对象与渲染指令。
  - 绘制层：将几何与样式转换为 Slint 的 Path/Rectangle/Text/Image 等控件；不支持的滤镜与复杂效果通过降级渲染或预处理位图。
  - 动画层：实现独立动画引擎支持 SMIL/CSS 关键帧，统一为属性动画（支持变量驱动、播放/暂停/恢复与时间线）。
  - 数据绑定：属性与变量的映射表达式，支持线性/脚本，含死区与节流。
  - 脚本层：解析 `<script>` 与 `on*` 事件，Rhai/JS 沙箱运行，白名单 API（readTag/writeTag/emitEvent/setTimeout/clearTimeout），禁用 `eval/Function/XMLHttpRequest` 与网络访问；设置超时与内存限制。
- 安全边界：
  - 发布校验阻断不合规脚本与外部资源；导入时将外部资源本地化或 Data URI。
  - Runtime 对脚本执行进行限流与隔离，所有副作用经过统一网关。

## 6. 技术选型清单
- Rust 2021/2024 Edition
- UI：Slint 1.9（桌面原生 UI）
- 异步：Tokio
- 序列化：Serde/JSON
- 数据库：SurrealDB（嵌入式文件/服务端）
- 日志与追踪：Tracing + Tracing-subscriber
- SVG 解析：xmltree、regex
- 脚本：Rhai（首选，轻量）、Boa(JS)（可选）

## 7. 非功能性设计
- 性能：
  - 渲染：工具箱列表虚拟化、画布渲染批处理、Path 复用；动画时间轴优化。
  - 数据：采集异步并发、写入批量化；UI 刷新与数据推送节流。
- 安全：
  - 沙箱与资源限制；发布校验与运行时监控；审计日志（后续）。
- 监控与日志：
  - 结构化日志，关键事件打点（发布、加载、脚本执行、报警）。
- 部署：
  - 单机与分布式模式；配置文件与环境变量覆盖；CI/CD 发布到 Config Server。

## 8. 风险评估与应对
- Slint 对高级 SVG 特性支持不足：
  - 应对：限定支持子集；复杂滤镜/蒙版通过预渲染；路径与样式转换器测试覆盖。
- 脚本安全与资源滥用：
  - 应对：强沙箱、白名单 API、时间/内存限制、执行日志与审计。
- 配置一致性与版本升级：
  - 应对：版本元数据与兼容标识；差异预览与回滚；拉取失败的缓存与重试策略。
- 协议多样性与适配：
  - 应对：驱动适配层抽象；逐步实现与用例驱动测试。

## 9. 核心流程时序图

### 9.1 发布流水线（含校验与双模式输出）
```mermaid
sequenceDiagram
  participant Editor
  participant Publish as PublishService
  participant FS as Local FS
  participant SDB as SurrealDB

  Editor->>Publish: build(project)
  Publish->>Publish: integrity_check(links, scripts)
  alt Local JSON
    Publish->>FS: write(project.rscada.json)
  else Config Server
    Publish->>SDB: push(config)
  end
  Publish-->>Editor: result(meta, errors?)
```

### 9.2 Runtime 加载（本地/服务双模式）
```mermaid
sequenceDiagram
  participant Runtime
  participant Loader as RuntimeLoadService
  participant FS as Local FS
  participant SDB as SurrealDB

  Runtime->>Loader: start()
  alt Local JSON
    Loader->>FS: read(project.rscada.json)
    Loader->>Loader: build_in_memory_model()
  else Config Server
    Loader->>SDB: fetch(config)
    Loader->>Loader: build_in_memory_model()
  end
  Loader-->>Runtime: ready()
```

### 9.3 SVG 渲染与动画/脚本执行
```mermaid
sequenceDiagram
  participant Editor
  participant Renderer as SvgRenderService
  participant Runtime
  participant ScriptHost

  Editor->>Renderer: import(svg)
  Renderer->>Renderer: parse(xmltree)+map(domain)
  Renderer->>Runtime: build(slint_components)
  Runtime->>Runtime: bind(props<->tags)
  Runtime->>Runtime: animate(timeline)
  Runtime->>ScriptHost: on_event(click)
  ScriptHost->>Runtime: readTag/writeTag (sandbox)
```

## 10. 实施路线图
- Sprint 1：发布与校验、Local JSON/Config Server 双模式输出。
- Sprint 2：Runtime 加载器与存储策略选择。
- Sprint 3：SVG 属性/脚本/动画解析与渲染适配层。
- Sprint 4：领域模型与持久化完善；测试与性能优化。
- Sprint 5：验收与风险清理，准备后续迭代（报警、配方、报表）。
