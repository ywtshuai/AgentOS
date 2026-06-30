# Agent-OS

Agent-OS 是基于 rCore-Tutorial v3 的教学操作系统扩展项目，面向 AI Agent OS 竞赛实现。项目把 AI Agent 作为操作系统的一等进程来支持，在内核中加入 Agent Context 内存区、结构化工具调用、Context Path 管理、心跳/消息唤醒以及按属性查询文件等机制。

系统运行目标是 RISC-V 64 QEMU。用户态 Agent 使用确定性的 demo 程序模拟 Agent Loop，不接入外部 LLM API。

## 赛题完成度

| 赛题模块 | 完成情况 | 对应实现 |
| --- | --- | --- |
| 任务一：Agent 进程创建与地址空间设计 | 已完成 | `sys_agent_create`、`sys_agent_info`、PCB Agent 元信息、64KB Agent Context 用户态映射 |
| 任务二：结构化交互接口 | 已完成 | `sys_tool_call`、`sys_tool_list`、固定二进制 Tool ABI、4 个内核工具 |
| 任务三：Context Path 管理 | 已完成 | `sys_context_push/query/rollback/clear`、路径配额、简化 FIFO 淘汰 |
| 任务四：文件系统查询扩展 | 已实现演示版 | 内存态文件属性表、多条件 AND 查询、查询访问次数对比 |
| 任务五：Agent Loop 内核运行机制 | 已实现核心机制 | 心跳唤醒、消息唤醒、`sys_agent_wait` 阻塞等待 |
| 任务六：综合演示与创新 | 已完成 | `agent_demo full` 的 Admin-Agent 综合场景 |

核心设计遵循机制与策略分离：内核负责 Agent 身份、资源配额、安全边界、工具分发和唤醒机制；用户态 Agent Context 保存高频访问的工具结果、Context Path 节点和策略缓存，Agent 可以直接读取，减少重复系统调用。

## 仓库结构

- `rcore/`：基于 rCore-Tutorial v3 的内核、用户态库和 demo 程序。
- `Docs/PLAN.md`：里程碑计划和执行协议。
- `Docs/CompetitionRequirements.md`：竞赛原始任务说明。
- `Docs/M0` 到 `Docs/M8`：每个里程碑的设计、实现日志和测试报告。
- `Docs/design.md`：Agent-OS 总体架构设计。
- `Docs/evaluation.md`：功能测试和性能评估。
- `Docs/AgentOSDesign.tex`：面向比赛提交的 LaTeX 设计文档。
- `scripts/check-env.ps1`：Windows PowerShell 环境检查脚本。

## 环境要求

需要安装：

- Rust 工具链，包括 `rustup`、`cargo` 和 `rustc`。
- `riscv64gc-unknown-none-elf` Rust target。
- `cargo-binutils`、`rust-src`、`llvm-tools-preview`。
- `make`。
- `qemu-system-riscv64`。

Windows PowerShell 下可运行：

```powershell
.\scripts\check-env.ps1
```

当前仓库验证过的构建方式使用 stable Rust 配合 `RUSTC_BOOTSTRAP=1`，用于兼容上游 rCore 代码中的 nightly feature。

## 编译

```bash
cd rcore/os
cargo +stable fmt
RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Afunction-casts-as-integer' cargo +stable check
RUSTUP_TOOLCHAIN=stable RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Afunction-casts-as-integer -Clink-arg=-Tsrc/linker.ld -Cforce-frame-pointers=yes' make kernel
rustup run stable rust-objcopy target/riscv64gc-unknown-none-elf/release/os --strip-all -O binary target/riscv64gc-unknown-none-elf/release/os.bin
RUSTUP_TOOLCHAIN=stable RUSTC_BOOTSTRAP=1 make fs-img
```

## 快速评审流程

完成编译后启动 QEMU：

```bash
cd rcore/os
make run
```

进入 usershell 后，建议优先运行：

```text
agent_demo full
agent_demo fs_query_bench
agent_m1
agent_m2
agent_m3
agent_m4
agent_m5
agent_m6
```

关键通过输出示例：

```text
[trace] Agent -> sys_agent_wait(); process leaves ready queue
[trace] Agent -> sys_tool_call(tool_id=1, params=0)
[trace] Kernel -> Agent Context: result_offset=104 result_len=56
[trace] Agent -> sys_context_push(tool_id=1, request_len=17, result_len=13)
[trace] Kernel -> Context Path: node_id=2 prev_id=1 request_offset=160 result_offset=177
[result] file_query matches=1 traversal=64 indexed=2
[agent_demo full] passed
[result] query_file matches=1 traversal=64 indexed=2 first=m7_b
[agent_demo fs_query_bench] passed
[agent_m6] passed
```

## 运行

```bash
cd rcore/os
make run
```

进入 usershell 后可运行：

```text
agent_m1
agent_m2
agent_m3
agent_m4
agent_m5
agent_m6
agent_demo basic
agent_demo loop
agent_demo fs_query_bench
agent_demo full
```

`agent_demo full` 是主要综合演示场景：Admin-Agent 通过心跳唤醒，查询系统状态，按属性查询文件，向 Worker-Agent 发送消息，并打印完整 Context Path。

录制演示视频时，建议重点展示 `agent_demo full` 中的运行轨迹输出：

```text
[trace] Agent -> sys_agent_wait(); process leaves ready queue
[trace] Agent -> sys_tool_call(tool_id=1, params=0)
[trace] Kernel -> Agent Context: result_offset=... result_len=...
[trace] Agent -> sys_context_push(tool_id=1, ...)
[trace] Kernel -> Context Path: node_id=... prev_id=...
```

这些行展示了 Agent-OS 的真实运行路径：Agent 进程阻塞等待内核事件，醒来后通过结构化系统调用请求内核工具，内核把结构化结果写入用户态 Agent Context，Agent 再把本轮请求/观察追加到 Context Path。

## Agent-OS 系统调用

| ID | 系统调用 | 功能 |
| --- | --- | --- |
| 500 | `sys_agent_create` | 将当前进程登记为 Agent，并映射 64KB Agent Context 区。 |
| 501 | `sys_agent_info` | 查询当前进程或指定 pid 的 Agent 元信息。 |
| 502 | `sys_tool_call` | 执行结构化内核工具请求，并把结果写入 Agent Context。 |
| 503 | `sys_tool_list` | 查询当前可用的内核工具列表。 |
| 504 | `sys_context_push` | 追加一个 Context Path 节点。 |
| 505 | `sys_context_query` | 查询近期 Context Path 节点。 |
| 506 | `sys_context_rollback` | 回滚 active Context Path 节点。 |
| 507 | `sys_context_clear` | 清空当前 Context Path。 |
| 508 | `sys_agent_heartbeat_set` | 配置 Agent Loop 心跳唤醒。 |
| 509 | `sys_agent_heartbeat_stop` | 停止心跳唤醒。 |
| 510 | `sys_agent_wait` | 挂起 Agent，直到心跳或消息事件唤醒。 |
| 511 | `sys_file_attr_set` | 为文件绑定可查询属性。 |
| 512 | `sys_file_attr_delete` | 删除文件属性项。 |

## 内核工具

| 工具 | 功能 |
| --- | --- |
| `get_system_status` | 返回进程、Agent、内存和时间摘要。 |
| `query_process` | 按进程状态和 Agent 类型查询进程。 |
| `send_message` | 发送结构化 Agent 消息，并唤醒目标 Agent。 |
| `query_file` | 按 `type`、`owner`、`tag`、`priority` 属性查询文件。 |
