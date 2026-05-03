# Typing Animal

[한국어](./README.md) | [English](./README.en.md) | [日本語](./README.ja.md) | [中文](./README.zh-CN.md)

Typing Animal 是一款 Windows 桌面玩具应用。当用户输入键盘时，一只小宠物会一起敲键盘。

应用的核心感受是“让人想一直打字的可爱感”和“自己的宠物正在陪自己一起工作”。应用可以使用内置动物素材立即运行，长期目标是让用户上传自己的宠物照片，并生成专属的打字宠物素材。

## 项目概览

- 名称：TypingPet
- 可执行文件名：`TypingPet.exe`
- 形式：Windows 专用便携式可执行文件
- 运行方式：无需安装的 `.exe`
- 最低支持 OS：Windows 10 或更高版本
- 默认行为：无需互联网连接即可使用
- AI 素材生成：仅在连接互联网时可用
- 发布方向：非商业免费发布
- 账号/支付：不需要
- 代码许可证：MIT

## 核心用户体验

1. 用户在任意程序中输入键盘。
2. 屏幕上的小窗口中，宠物会根据输入速度交替用左爪/右爪按键盘。
3. 输入停止后，宠物会坐着不动；过一段时间会打瞌睡；再过一段时间会睡着。
4. 快速输入时，会以更快的动画速度进行反应。
5. 用户可以选择默认动物，也可以选择自己生成的宠物素材。

## 应用行为规格

- 窗口大小：固定 128x128
- 源素材尺寸：512x512
- 显示方式：将 512x512 源素材渲染到 128x128 窗口内
- 窗口位置：始终置顶
- 窗口移动：可用鼠标拖动
- 显示形式：非全屏，不干扰其他工作的迷你悬浮层
- 背景：只显示动物和小键盘物件，其余部分透明
- 透明区域点击：尽可能让点击穿透到下方应用
- 任务栏：显示图标
- 点击任务栏图标：只聚焦应用
- 键盘输入检测：响应 OS 可检测到的所有键盘输入
- 输入排除选项：无
- 内存目标：RAM 最大使用目标为 250MB
- 启动时动物选择：自动应用上次选择的动物
- 默认位置：记住上次窗口位置，并在下次启动时恢复
- 首次启动位置：如果没有保存位置，则显示在屏幕右下角

## Hover UI

平时不在应用上显示任何按钮。

当鼠标悬停在应用上时，右上角会出现两个 20x20 按钮。

- 设置按钮：显示在 `X` 按钮左侧
- 退出按钮：显示为最右侧的 `X`

支持两种退出方式。

- 从任务栏退出应用
- 点击 hover 时显示的 `X` 按钮

## 设置 UI

点击设置图标后，显示用于选择动物和生成素材的设置 UI。

不建议把设置强行放进 128x128 的主窗口中，建议打开独立设置窗口或小面板。

- 设置窗口大小：360x480
- 设置窗口位置：始终置顶
- 设置窗口显示方式：保持主宠物窗口显示，单独显示设置窗口

设置 UI 包含的功能：

- 选择默认动物
- 选择用户生成素材
- 开始 AI 素材生成
- 输入/保存/删除 API key
- 恢复默认素材

## 默认动物

默认动物共 3 种。

- 猫
- 狗
- 刺猬

每种动物都有 7 张必需素材。

## 必需素材

每种动物需要以下 7 个 PNG 文件。

| 文件名 | 说明 |
| --- | --- |
| `idle.png` | 坐着的状态 |
| `press_left.png` | 用左爪按键盘的状态 |
| `press_right.png` | 用右爪按键盘的状态 |
| `nod_off_1.png` | 头向左偏、打瞌睡的状态 |
| `nod_off_2.png` | 头向右偏、打瞌睡的状态 |
| `sleep_1.png` | 趴着吸气状态，鼻涕泡较小，嘴微微张开 |
| `sleep_2.png` | 趴着呼气状态，鼻涕泡较大，嘴更小 |

## 素材规格

- 格式：透明背景 PNG
- 源尺寸：512x512
- 显示尺寸：128x128
- 风格：像素图
- 目标：保持小窗口，同时允许用更细的像素单位绘制更丰富的细节
- 键盘：不使用许多小按键，而是将左右两个大而柔软的按钮与宠物一起整合到每一帧中
- 基准点：
  - `press_left.png` 和 `press_right.png` 应保持身体中心和键盘位置固定。
  - `press_left.png` 按下左侧大按钮，`press_right.png` 按下右侧大按钮。
  - `nod_off_1.png` 和 `nod_off_2.png` 只自然改变头部方向。
  - `sleep_1.png` 和 `sleep_2.png` 应保持身体位置固定，只改变呼吸、鼻涕泡和嘴形。

## 动画状态

| 状态 | 条件 | 动作 |
| --- | --- | --- |
| `typing` | 发生键盘输入 | 交替播放 `press_left.png` 和 `press_right.png` |
| `fast_typing` | 2 秒内输入 10 次以上 | 以更快 FPS 播放打字动画 |
| `idle` | 700ms 以上无输入 | 显示 `idle.png` |
| `nod_off` | 20 秒以上无输入 | 循环 `nod_off_1.png` 和 `nod_off_2.png` |
| `sleep` | 40 秒以上无输入 | 循环 `sleep_1.png` 和 `sleep_2.png` |

快速打字特殊演出是后续低优先级功能。例如输入速度超过一定阈值时，可以添加宠物眼睛发红光并更动态地敲键盘的效果。

## 事件规则

- 不保存键盘输入内容。
- 只使用键盘输入时间和次数。
- 每次 `keydown` 事件都更新 `lastTypedAt`。
- 300-700ms 没有输入时，退出 typing 状态。
- 700ms 以上没有输入时，切换到 `idle` 状态。
- 20 秒以上没有输入时，切换到 `nod_off` 状态。
- 40 秒以上没有输入时，切换到 `sleep` 状态。
- 根据连续输入速度改变动画 FPS。

## 本地存储结构

素材和设置不保存到系统文件夹，而是以可执行文件所在文件夹为基准保存。

```text
TypingPet.exe
assets/
  cat/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
  dog/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
  hedgehog/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
  user/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
config/
  settings.json
  secret.dat
```

开发中制作的默认动物 PNG 也保存到同样结构中。

- 猫：`assets/cat/`
- 狗：`assets/dog/`
- 刺猬：`assets/hedgehog/`
- 用户生成素材：`assets/user/`

应用图标是构建资源，应保存为 `resources/app.ico`。

`settings.json` 中保存的值：

- 上次选择的动物
- 上次主窗口位置
- 设置窗口位置
- 是否使用用户素材
- API 提供者选择值
- 是否启用快速打字特殊演出

如果可执行文件位于无法写入的文件夹，则不继续保存素材，并显示错误提示。

示例提示：

```text
这里不能保存哦。
请将 TypingPet.exe 移动到可写入的文件夹后重新运行。
```

## AI 素材生成

AI 素材生成是必需功能，但应设计为与默认应用行为分离的在线功能。

用户输入图片：

- 正脸照片
- 侧脸照片
- 全身照片

推荐输入 4 张图片。

- 正脸照片
- 左侧脸照片
- 右侧脸照片
- 全身照片

生成流程：

1. 上传用户照片
2. 移除背景
3. 提取动物身份特征
4. 转换为像素风格
5. 生成 7 个姿势对应的图片
6. 移除生成图片的背景
7. 后处理为 512x512 透明 PNG
8. 校正基准点
9. 将生成结果保存到 `assets/user/`
10. 生成完成后立即删除上传的原始照片

AI 生成失败时的处理：

- 显示错误消息。
- 如果已有用户素材，则保留现有用户素材。
- 如果没有用户素材或无法使用，则恢复默认素材。

## AI 模型/服务器方向

即使使用开源模型，也不建议把图片生成模型内置到应用中。

原因：

- 图片生成模型通常需要数 GB 以上的模型文件。
- 很多模型需要 GPU 或较高 VRAM。
- 这不符合无需安装的单个 `.exe` 和 250MB RAM 目标。

推荐结构：

- 应用本体保持为轻量离线 `.exe`。
- AI 生成仅在连接互联网时作为独立在线生成模式提供。
- 用户自行申请并输入 API key。
- 只将生成结果 PNG 保存到本地。
- 之后应用使用不需要互联网。

调研日期：2026-05-03

AI 素材生成所需能力：

- 能使用宠物照片作为参考图片。
- 能保持身份一致，使结果看起来像同一只动物。
- 能分别生成 7 个姿势。
- 能转换为像素风格。
- 能后处理为 512x512 透明 PNG。

候选比较：

| 候选 | 许可证 | 优点 | 缺点 | 对本项目的适配度 |
| --- | --- | --- | --- | --- |
| FLUX.2-klein-4B | Apache 2.0 | 4B 级模型，支持生成/编辑/多参考，支持 Diffusers/ComfyUI，消费级 GPU 约需 13GB VRAM | 对应用内置来说仍然太大 | 第一选择 |
| Qwen-Image-Edit | Apache 2.0 | 图像编辑能力强，适合 semantic/appearance editing | 20B 级，存储和运行成本较大 | 高质量替代 |
| FLUX.2-dev | 非商业许可证 | 开放权重模型中的顶级质量，单/多参考编辑能力强 | 32B 级，非常重，受限模型 | 研究/实验 |
| FLUX.1-schnell | Apache 2.0 | 快速，许可证简单 | 在现代编辑/多参考流程中弱于 FLUX.2 | 备用候选 |
| Stable Diffusion 3.5 Large | Stability AI Community License | 质量、提示理解和生态较好 | 多参考身份保持需要额外配置 | 备用候选 |
| SDXL | OpenRAIL++ | LoRA/IP-Adapter/ControlNet 生态非常成熟 | 基础质量和提示理解低于新模型 | 低成本 fallback |

当前第一推荐模型：

- 生成/编辑模型：`FLUX.2-klein-4B`
- 背景移除模型：`BiRefNet`
- 辅助背景移除候选：`RMBG-2.0`

选择理由：

- `FLUX.2-klein-4B` 使用 Apache 2.0，并且在一个模型中支持文本生成、图片编辑和多参考编辑。
- 它最符合使用宠物正面/侧面/全身照片，生成同一角色多个姿势的需求。
- 与 `FLUX.2-dev` 或 `Qwen-Image-Edit` 相比更轻，适合免费非商业项目中的用户自带 API key 方式。
- `BiRefNet` 使用 MIT 许可证，专注背景移除和 mask 生成，适合透明 PNG 后处理。
- `RMBG-2.0` 质量较高，但属于 CC BY-NC 4.0 系列，因此在免费非商业项目中作为辅助候选。

API 提供者推荐：

1. 第一支持：Replicate
2. 第二支持：Hugging Face Inference Endpoint
3. 开发者选项：用户自行运行的 ComfyUI 本地服务器

推荐 Replicate 作为第一选择的原因：

- 容易构建“用户自行申请并输入 API key”的流程。
- 容易在同一个 API 提供者流程中连接 `FLUX.2-klein-4B` 和背景移除模型。
- 应用只需在本地保存 API key 和生成结果 PNG。

Hugging Face Inference Endpoint 需要用户自行部署端点，因此对普通用户较难，但在开源模型选择和控制权方面最好。

ComfyUI 本地服务器是开发者/高级用户选项。如果用户拥有 GPU 环境并打开如 `http://localhost:8188` 的本地端点，应用可以向该服务器发送生成请求。

注意：

- 即使模型是开源的，API 调用也可能产生费用。
- API 提供者对上传文件的保存政策不同，实际实现时必须确认各提供者的隐私和文件保留政策。
- 应用层面应在请求完成后立即删除本地临时文件，并明确说明不进行服务器保存的政策。

参考链接：

- [FLUX.2-klein-4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B)
- [FLUX.2-dev](https://huggingface.co/black-forest-labs/FLUX.2-dev)
- [Qwen-Image-Edit](https://huggingface.co/Qwen/Qwen-Image-Edit)
- [Stable Diffusion 3.5 Large](https://huggingface.co/stabilityai/stable-diffusion-3.5-large)
- [BiRefNet](https://huggingface.co/ZhengPeng7/BiRefNet)
- [RMBG-2.0](https://huggingface.co/briaai/RMBG-2.0)
- [Replicate FLUX.2-klein-4B](https://replicate.com/black-forest-labs/flux-2-klein-4b)
- [Hugging Face Inference Endpoints](https://huggingface.co/docs/huggingface_hub/en/guides/inference_endpoints)

## API key 存储

用户 API key 在本地加密保存。

Windows 下的候选方案：

- Windows DPAPI
- Windows Credential Manager
- 使用 DPAPI 加密的 `config/secret.dat`

为了保持便携式执行结构，优先考虑将加密数据保存到 `config/secret.dat`。

## 隐私原则

- 不保存键盘输入内容。
- 只使用输入次数和时间信息来计算动画状态。
- 用户照片在 AI 生成完成后立即删除。
- 不将原始照片保存到服务器。
- 只在本地保存生成的 7 张 PNG。

## 技术方向

考虑到 Windows 专用、无需安装的 `.exe`、RAM 250MB 限制，相比 Electron，更适合使用原生应用结构。

确定技术：

- Rust + Win32 API

fallback 候选：

- C# WPF/WinUI self-contained

主要实现要素：

- 全局键盘输入检测
- 128x128 透明 always-on-top 窗口
- 512x512 源素材渲染
- PNG 帧切换动画
- 鼠标 hover 按钮显示
- 鼠标拖动移动
- 任务栏图标
- 本地设置/素材存储
- API key 本地加密存储

## MVP 范围

第一版 MVP：

- Windows 可执行文件
- 128x128 always-on-top 透明窗口
- 将 512x512 源素材显示在 128x128 窗口中
- 猫/狗/刺猬默认素材
- 全局键盘输入响应
- `typing`, `idle`, `nod_off`, `sleep` 状态切换
- hover 时显示设置按钮和退出按钮
- 任务栏图标
- 点击任务栏图标时聚焦应用
- 360x480 设置窗口
- 设置窗口 always-on-top
- 自动应用最后选择的动物
- 记住最后窗口位置
- 使用以可执行文件位置为基准的 `assets/`, `config/`

第二阶段功能：

- 用户 API key 输入/加密存储
- Replicate API 集成
- Hugging Face Inference Endpoint 集成
- ComfyUI 本地服务器集成
- 基于宠物照片的 AI 素材生成
- 应用 `assets/user/`
- 生成失败时恢复默认素材

低优先级功能：

- 快速打字特殊演出
- 眼睛发红光的高速打字状态
- 增加动物
- 素材预设分享
- 用户自定义键盘物件
