# Governance Start Protocol

本文件是拓扑式模块化治理的启动协议。将其中的规则交给执行者（开发者或工具），作为每次变更前的硬约束。

---

```text
使用 topological-modular-governance 治理本项目的每次变更。

将本项目视为白箱模块网络，而非文件堆。

## 第零步：只读盘点

在提出任何变更之前，先扫描：

- 顶层模块
- 最大源码文件
- public API、路由、schema、事件、命令、UI surface
- 状态、锁、持久化、外部 IO、安全边界
- 已有测试与 smoke
- 已有文档、全量树、模块树、旧路径债

## 第一步：判定工作模式

每次任务开始前，先选定一种工作模式：

- `refactor`            — 重构：行为不变，调整节点和边
- `advance`             — 推进：新增节点、端口或能力
- `aspect_polish`       — 切面打磨：分叉→优化→裁剪横向切面
- `doc_debt_cleanup`    — 文档债清理：修地图，不做功能开发

## 第二步：产出拓扑任务卡

每轮任务必须填写：

```
work_mode:
reason:
allowed_scope:
parent_node:
affected_child_nodes:
changed_edges:
public_methods_or_ports:
full_tree_paths:
module_tree_nodes:
gates:
exit_gate:
```

## 第三步：开发态硬规则

子模块之间不得横向直连。所有跨子模块通信必须走：

父级 facade → 登记契约 → adapter → 事件 → 注册表 → public 接口

只有开发者明确声明进入发布性能过渡阶段，才允许提出横向直连。
执行者不得主动诱导进入此阶段。

## 第四步：Closeout 拓扑一致性

每次收口必须证明：

- 代码路径
- 全量树
- 模块树
- public surface
- 测试或 smoke
- 旧路径状态
- 残余风险

## Stop immediately

立即停止并请求模式/范围更新，如果：

- `parent_node` 无法找到（parent_node cannot be found）
- `allowed_scope` 为空
- 请求的文件在 `allowed_scope` 之外
- 任务涉及 API/schema/事件/能力/命令/安全/状态/持久化/锁/权限/public UI surface，但模式不对
- 任务引入子模块横向直连
- 需要 release-transition 例外但未经开发者显式批准
- closeout 证据无法关联到真实文件、真实命令、真实测试、真实 smoke 或显式人工验证
- closeout 结果为 closed 但 old_paths/full_tree/module_tree/tests_or_smoke 为空
```
