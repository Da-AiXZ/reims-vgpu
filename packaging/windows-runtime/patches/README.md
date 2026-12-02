# 运行时源码与依赖补丁

便携运行时由本仓库的 [Preview CI](../../../.github/workflows/runtime-preview.yml) 构建，使用以下源码分支。

| 组件 | 源码 | 维护范围 |
| :--- | :--- | :--- |
| Reims vGPU | [`reims-go/reims-vgpu`](https://github.com/reims-go/reims-vgpu/tree/intel-vm-suspend) | GPU 挂起重放、窗口和 CLI 兼容性修复 |
| QEMU | [`reims-go/qemu-reims-vgpu`](https://github.com/reims-go/qemu-reims-vgpu/tree/intel-vm-suspend) | Windows WHPX、文件迁移和设备状态保存恢复 |

Reims vGPU 分支通过 `vendor/qemu` 固定 QEMU 提交，并在 `reims-go-runtime.json` 声明运行时能力。更新 QEMU 时先把新提交推到 QEMU fork，再更新 Reims vGPU 的子模块指针。Reims-Go 构建据此记录两个源码仓库及提交号。

Alpha 编号与挂起兼容判定见 [Alpha 运行时编号与挂起兼容性规范](../versioning.md)。

## 构建时应用的依赖补丁

[`series.txt`](series.txt) 是可执行清单。依赖检出版本由 Reims vGPU 源码固定。补丁冲突会停止构建。

| 补丁 | 依赖 | 作用 |
| :--- | :--- | :--- |
| [`reims-util-parallel-offline-download.patch`](reims-util-parallel-offline-download.patch) | `steelbrain/reims-util` | 有 Apple 分块校验数据时并发下载离线安装包，按顺序验证并写入镜像。 |
| [`metal2vulkan-snapshot-replay.patch`](metal2vulkan-snapshot-replay.patch) | `steelbrain/metal2vulkan` | 读取和恢复缓冲、纹理及事件状态，为 GPU 挂起重放提供依赖。 |
| [`metal2vulkan-psb-address-carry.patch`](metal2vulkan-psb-address-carry.patch) | `steelbrain/metal2vulkan` | 恢复 64 位 GPU 地址时显式处理低位进位。 [组织 fork 提交](https://github.com/reims-go/metal2vulkan/commit/729d91d23bb56a99f2b5b74d3d3445c65cc1cdf1) |
| [`metal2vulkan-dynamic-attachment-feedback.patch`](metal2vulkan-dynamic-attachment-feedback.patch) | `steelbrain/metal2vulkan` | 原生附件反馈要求设备同时报告反馈布局和动态反馈能力，其余设备通过影子纹理读取附件。 [组织 fork 提交](https://github.com/reims-go/metal2vulkan/commit/ea695f945626f15c27ac9b463ba4160c65530b43) |
| [`metal2vulkan-static-attachment-feedback.patch`](metal2vulkan-static-attachment-feedback.patch) | `steelbrain/metal2vulkan` | 保留上述能力要求，以静态颜色附件反馈管线替代逐 draw 切换动态状态，修复桌面暗屏。 |
| [`metal2vulkan-places-texture-pool.patch`](metal2vulkan-places-texture-pool.patch) | `steelbrain/metal2vulkan` | 将 `Places` 纹理分配与可重放缓冲区分开。挂起恢复仍可按捕获地址重建缓冲区。 |

构建通过 Cargo 的本地源码覆盖使用已打补丁的 `metal2vulkan`。客户端的运行时包格式见[便携运行时规范](https://github.com/Nwflower/Reims-Go/blob/main/docs/portable-runtime-spec.md)。

---

## 关注中的上游 PR 与演进

跟踪仓库：[`steelbrain/reims-vgpu`](https://github.com/steelbrain/reims-vgpu) 与 [`steelbrain/reims-util`](https://github.com/steelbrain/reims-util)。

| 上游方向 / PR | 价值与影响 | 合入后的跟进动作 |
| :--- | :--- | :--- |
| `#153` 图形呈现 | Windows NVIDIA MAILBOX/FIFO 首帧优化，改善高帧率与首帧延迟 | 随每日 `alpha` 构建进入冒烟验证 |
| `#152` 平台层 | 原生 Windows Vulkan 后端，降低图形适配开销 | 升级运行时并对比帧率与稳定性 |
| `#107` 图形内存 | 采样纹理回读就地消费，减少内存拷贝 | 随运行时升级纳入 |
| `#123` 窗口体验 | `Ctrl+Alt+Enter` 运行中热切全屏 | 同步界面快捷键提示 |
| `#172` 窗口体验 | Windows 拖动窗口动态贴合，消除缩放黑边 | 验证多显示器与高 DPI 缩放 |
| `Win → Command` | 自由指针模式下 Windows 键映射 macOS Command | 合入后移除前端相关提示 |
| `reims-util` 语言参数 | 支持 `opencore --lang` 并在重建 OpenCore 时保留 `prev-lang:kbd` | 合入后可逐步简化本仓 `internal/opencore` 补丁重写 |

---

## 补丁退役检查表

每日构建会跳过已合入的等价补丁，并在日志中报告。确认后按以下步骤清理。

1. 删除 `patches/` 下对应的 `.patch` 文件，并同步更新 [`series.txt`](series.txt) 与本文件。
2. 等待下一次定时构建，或在 Reims vGPU fork 手动触发 [Preview 工作流](https://github.com/reims-go/reims-vgpu/actions/workflows/runtime-preview.yml)。
3. 在真实宿主运行 [`smoke-runtime.ps1`](../scripts/smoke-runtime.ps1) 完成冒烟并人工确认后，将对应 Release 升级为 `stable`。
