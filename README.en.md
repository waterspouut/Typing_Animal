# Typing Animal

[한국어](./README.md) | [English](./README.en.md) | [日本語](./README.ja.md) | [中文](./README.zh-CN.md)

Typing Animal is a Windows desktop toy app where a small pet taps a keyboard together with the user whenever the user types.

The core feeling of the app is "cuteness that makes you want to keep typing" and "the feeling that my pet is working with me." The app can be used immediately with built-in animal assets, and the long-term goal is to let users upload photos of their own pets and generate personalized typing pet assets.

## Project Overview

- Name: TypingPet
- Executable name: `TypingPet.exe`
- Form: Windows-only portable executable
- Run method: Install-free `.exe`
- Minimum supported OS: Windows 10 or later
- Default behavior: Usable without an internet connection
- AI asset generation: Available only when connected to the internet
- Distribution direction: Free, non-commercial release
- Account/payment: Not required
- Code license: MIT

## Core User Experience

1. The user types in any program.
2. A small window on the screen shows a pet pressing the keyboard with its left and right paws in rhythm with typing speed.
3. When typing stops, the pet sits still, then nods off after some time, and eventually falls asleep.
4. Fast typing triggers faster animation.
5. The user can choose either a default animal or a custom-generated pet asset.

## App Behavior Specification

- Window size: fixed at 128x128
- Source asset size: 512x512
- Display behavior: render 512x512 source assets into the 128x128 window
- Window position: Always on top
- Window movement: Draggable with the mouse
- Screen behavior: Not fullscreen; a small overlay that does not interfere with other work
- Background: Only the animal and a small keyboard object are visible; everything else is transparent
- Transparent area clicks: Clicks should pass through to the app underneath when possible
- Taskbar: Show an icon
- Taskbar icon click: Only focuses the app
- Keyboard input detection: Reacts to all keyboard input that can be detected by the OS
- Input exclusion option: None
- Memory target: Maximum RAM usage target of 250MB
- Animal selection on startup: Automatically apply the last selected animal
- Default position: Remember the last window position and restore it on the next launch
- First-launch position: Show at the bottom-right of the screen if no saved position exists

## Hover UI

Normally, no buttons are shown on top of the app.

When the mouse hovers over the app, two 20x20 buttons appear in the top-right corner.

- Settings button: Displayed to the left of the `X` button
- Exit button: Displayed as `X` at the far right

The app supports two exit methods.

- Exit from the taskbar
- Click the `X` button shown on hover

## Settings UI

Clicking the settings icon opens the settings UI for animal selection and asset generation.

Instead of forcing settings into the 128x128 main window, a separate settings window or compact panel is recommended.

- Settings window size: 360x480
- Settings window position: Always on top
- Settings window behavior: Keep the main pet window visible and show settings separately

Settings UI features:

- Select a default animal
- Select user-generated assets
- Start AI asset generation
- Enter/save/delete API key
- Restore default assets

## Default Animals

There are 3 default animals.

- Cat
- Dog
- Hedgehog

Each animal has 7 required assets.

## Required Assets

Each animal requires the following 7 PNG files.

| File name | Description |
| --- | --- |
| `idle.png` | Sitting state |
| `press_left.png` | Pressing the keyboard with the left paw |
| `press_right.png` | Pressing the keyboard with the right paw |
| `nod_off_1.png` | Nodding off with the head leaning left |
| `nod_off_2.png` | Nodding off with the head leaning right |
| `sleep_1.png` | Lying down while inhaling, small snot bubble, mouth slightly open |
| `sleep_2.png` | Lying down while exhaling, large snot bubble, mouth smaller |

## Asset Specification

- Format: Transparent PNG
- Source size: 512x512
- Display size: 128x128
- Style: Pixel art
- Goal: keep the app tiny while allowing more detailed smaller-pixel artwork
- Keyboard: integrated into each frame with the pet, using two large soft buttons instead of many tiny keys
- Anchor rules:
  - `press_left.png` and `press_right.png` should keep the body center and keyboard position fixed.
  - `press_left.png` should press the large left button, and `press_right.png` should press the large right button.
  - `nod_off_1.png` and `nod_off_2.png` should only change the head direction naturally.
  - `sleep_1.png` and `sleep_2.png` should keep the body position fixed and only change breathing, snot bubble, and mouth shape.

## Animation States

| State | Condition | Behavior |
| --- | --- | --- |
| `typing` | Keyboard input occurs | Alternates `press_left.png` and `press_right.png` |
| `fast_typing` | 10 or more inputs within 2 seconds | Plays typing animation at a faster FPS |
| `idle` | No input for 700ms or more | Shows `idle.png` |
| `nod_off` | No input for 20 seconds or more | Loops `nod_off_1.png` and `nod_off_2.png` |
| `sleep` | No input for 40 seconds or more | Loops `sleep_1.png` and `sleep_2.png` |

The special fast-typing effect is a lower-priority feature. For example, if typing exceeds a certain speed, the pet can dynamically press the keyboard with glowing red eyes.

## Event Rules

- Keyboard input content is not saved.
- Only keyboard input time and count are used.
- Update `lastTypedAt` on every `keydown` event.
- If there is no input for 300-700ms, leave the typing state.
- If there is no input for 700ms or more, switch to `idle`.
- If there is no input for 20 seconds or more, switch to `nod_off`.
- If there is no input for 40 seconds or more, switch to `sleep`.
- Change animation FPS according to continuous typing speed.

## Local Storage Structure

Assets and settings are stored relative to the folder where the executable is located, not in a system folder.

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

Default animal PNG files should be placed in the same structure during development.

- Cat: `assets/cat/`
- Dog: `assets/dog/`
- Hedgehog: `assets/hedgehog/`
- User-generated assets: `assets/user/`

The app icon is a build resource and should be saved as `resources/app.ico`.

Values stored in `settings.json`:

- Last selected animal
- Last main window position
- Settings window position
- Whether user assets are enabled
- Selected API provider
- Whether the fast-typing special effect is enabled

If the executable is located in a folder that cannot be written to, asset saving should not proceed and an error should be shown.

Example message:

```text
I cannot save things here.
Please move TypingPet.exe to a writable folder and run it again.
```

## AI Asset Generation

AI asset generation is required, but it should be designed as an online feature separated from the default app behavior.

User input images:

- Front-facing face photo
- Side face photo
- Full-body photo

Recommended input is 4 images.

- Front-facing face photo
- Left-side face photo
- Right-side face photo
- Full-body photo

Generation pipeline:

1. Upload user photos
2. Remove background
3. Extract animal identity
4. Convert to pixel style
5. Generate 7 pose-specific images
6. Remove generated image backgrounds
7. Post-process into 512x512 transparent PNG
8. Adjust anchors
9. Save the results to `assets/user/`
10. Delete uploaded original photos immediately after generation

AI generation failure handling:

- Show an error message.
- Keep existing user assets if they exist.
- Restore default assets if user assets do not exist or cannot be used.

## AI Model/Server Direction

Even when using open-source models, bundling an image generation model inside the app is not recommended.

Reasons:

- Image generation models usually require model files of several GB or more.
- Many require a GPU or high VRAM.
- This does not fit the install-free single `.exe` and 250MB RAM target.

Recommended structure:

- Keep the main app as a lightweight offline `.exe`.
- Provide AI generation only as a separate online generation mode.
- Let users issue and enter their own API keys.
- Save only generated PNG results locally.
- Afterwards, app usage works without internet.

Research date: 2026-05-03

Capabilities required for AI asset generation:

- Use pet photos as reference images.
- Preserve identity so the generated results look like the same animal.
- Generate each of the 7 poses.
- Convert to pixel style.
- Post-process into 512x512 transparent PNGs.

Candidate comparison:

| Candidate | License | Strengths | Weaknesses | Fit for this project |
| --- | --- | --- | --- | --- |
| FLUX.2-klein-4B | Apache 2.0 | 4B-class model, supports generation/editing/multi-reference, supports Diffusers/ComfyUI, about 13GB VRAM on consumer GPU | Still too large to bundle into the app | 1st choice |
| Qwen-Image-Edit | Apache 2.0 | Strong image editing, good for semantic/appearance editing | 20B-class, large storage and runtime cost | High-quality alternative |
| FLUX.2-dev | Non-commercial license | Top-tier open-weight quality, strong single/multi-reference editing | 32B-class, very heavy, gated model | Research/experiment |
| FLUX.1-schnell | Apache 2.0 | Fast and simple license | Weaker than FLUX.2 for modern editing/multi-reference workflows | Backup candidate |
| Stable Diffusion 3.5 Large | Stability AI Community License | Good quality, prompt understanding, and ecosystem | Needs separate setup for multi-reference identity preservation | Backup candidate |
| SDXL | OpenRAIL++ | Mature LoRA/IP-Adapter/ControlNet ecosystem | Base quality and prompt following are lower than newer models | Low-cost fallback |

Current first-choice models:

- Generation/editing model: `FLUX.2-klein-4B`
- Background removal model: `BiRefNet`
- Secondary background removal candidate: `RMBG-2.0`

Selection rationale:

- `FLUX.2-klein-4B` is Apache 2.0 and supports text-based generation, image editing, and multi-reference editing in one model.
- It fits the requirement of using front/side/full-body pet photos to create several poses of the same character.
- It is lighter than `FLUX.2-dev` or `Qwen-Image-Edit`, making it a good fit for a free non-commercial project using user-provided API keys.
- `BiRefNet` uses the MIT license and is specialized for background removal and mask generation, making it suitable for transparent PNG post-processing.
- `RMBG-2.0` has strong quality but uses a CC BY-NC 4.0-style license, so it is listed as a secondary candidate for a free non-commercial project.

Recommended API providers:

1. First support: Replicate
2. Second support: Hugging Face Inference Endpoint
3. Developer option: User-hosted ComfyUI local server

Why Replicate is recommended first:

- It is easy to build a flow where users issue and enter their own API keys.
- It is easy to connect `FLUX.2-klein-4B` and background removal models through one API provider flow.
- The app only needs to store the API key and generated PNG files locally.

Hugging Face Inference Endpoint is harder for general users because they must deploy their own endpoint, but it provides the most control over open-source model selection.

ComfyUI local server is an option for developers and advanced users. If the user has a GPU environment and opens a local endpoint such as `http://localhost:8188`, the app can send generation requests to that server.

Notes:

- API calls may still cost money even when the model is open source.
- API providers have different uploaded-file retention policies, so each provider's privacy and file-retention policy must be checked during implementation.
- At the app level, local temporary files should be deleted immediately after requests complete, and the no-server-storage policy should be clearly communicated.

References:

- [FLUX.2-klein-4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B)
- [FLUX.2-dev](https://huggingface.co/black-forest-labs/FLUX.2-dev)
- [Qwen-Image-Edit](https://huggingface.co/Qwen/Qwen-Image-Edit)
- [Stable Diffusion 3.5 Large](https://huggingface.co/stabilityai/stable-diffusion-3.5-large)
- [BiRefNet](https://huggingface.co/ZhengPeng7/BiRefNet)
- [RMBG-2.0](https://huggingface.co/briaai/RMBG-2.0)
- [Replicate FLUX.2-klein-4B](https://replicate.com/black-forest-labs/flux-2-klein-4b)
- [Hugging Face Inference Endpoints](https://huggingface.co/docs/huggingface_hub/en/guides/inference_endpoints)

## API Key Storage

User API keys are stored locally with encryption.

Windows candidates:

- Windows DPAPI
- Windows Credential Manager
- `config/secret.dat` encrypted with DPAPI

To preserve the portable executable structure, storing encrypted data in `config/secret.dat` should be reviewed first.

## Privacy Principles

- Keyboard input content is not saved.
- Only input count and time data are used for animation state calculation.
- User photos are deleted immediately after AI generation completes.
- Original photos are not stored on the server.
- Only the generated 7 PNG files are stored locally.

## Technical Direction

Considering Windows-only support, install-free `.exe`, and the 250MB RAM limit, a native app is more suitable than Electron.

Selected technology:

- Rust + Win32 API

Fallback candidate:

- C# WPF/WinUI self-contained

Main implementation elements:

- Global keyboard input detection
- 128x128 transparent always-on-top window
- 512x512 source asset rendering
- PNG frame-switching animation
- Mouse hover button display
- Mouse drag movement
- Taskbar icon
- Local settings/asset storage
- Local encrypted API key storage

## MVP Scope

First MVP:

- Windows executable
- 128x128 transparent always-on-top window
- Render 512x512 source assets inside the 128x128 window
- Default cat/dog/hedgehog assets
- Global keyboard input response
- State transitions for `typing`, `idle`, `nod_off`, and `sleep`
- Settings and exit buttons shown on hover
- Taskbar icon
- Focus app when taskbar icon is clicked
- 360x480 settings window
- Always-on-top settings window
- Automatically apply last selected animal
- Remember last window position
- Use `assets/` and `config/` relative to executable location

Second-phase features:

- User API key entry/encrypted storage
- Replicate API integration
- Hugging Face Inference Endpoint integration
- ComfyUI local server integration
- Pet-photo-based AI asset generation
- Apply `assets/user/`
- Restore default assets on generation failure

Lower-priority features:

- Special fast-typing effect
- High-speed typing state with glowing red eyes
- Additional animals
- Asset preset sharing
- User-custom keyboard object
