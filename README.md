<img src="src-tauri/icons/128x128.png" width="72" alt="My STT logo">

# My STT

Fast, private dictation for Windows. Press a key, talk, and the text is typed where your cursor is. Everything runs on your own computer.

My STT is a personal fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais and contributors, tuned for one model: [Cohere Transcribe 2.0](https://huggingface.co/handy-computer/cohere-transcribe-2.0-gguf). Nearly all of the app is their work. If you want a supported app with installers for Windows, macOS and Linux, use Handy.

## What this fork changes

- **Transcribes while you talk.** Handy decodes Cohere Transcribe 2.0 only after you stop. Here, long recordings are cut at pauses, about every 15 seconds, and decoded as you go.
- **Live drafts.** The words you have just said appear in the overlay and correct themselves as you continue.
- **A quicker finish.** If you pause before you stop, the last draft already covers everything you said and is used as the result.
- **A quicker start on Windows.** The microphone stays connected but switched off between recordings, so it doesn't have to be set up again each time you press the key.
- **Paste where you started.** An option on Windows: talk while you look at other windows, and the text goes back to the one you started in.
- **Clean text.** Cohere's clean transcript style is on with the "Remove Filler Words" setting, so "uh", repeated words and false starts are left out.
- **Tray only on Windows.** The window has no taskbar button, and closing or minimizing it keeps the app running in the tray.
- **No update checks**, and its own name, icon and colours.

## Speed

Measured with the 2B model (Q8) on a laptop RTX 4060, with recordings played at speaking speed:

| Recording  | Wait after it ends |
| ---------- | ------------------ |
| 11 seconds | 0.2 to 0.35 s      |
| 35 seconds | 0.5 to 0.8 s       |

The 2B model uses about 2.5 GB of video memory while loaded. The smaller [Nano model](https://huggingface.co/handy-computer/cohere-transcribe-2.0-nano-gguf) uses about 0.7 GB.

This fork carries a [changed copy](src-tauri/vendor/handy-recorder/CHANGES.md) of Handy's recorder library, [handy-recorder](https://github.com/handy-computer/handy-recorder).

## Build it

There are no downloads here; you build it yourself. Set up the tools in [BUILD.md](BUILD.md), then:

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-F32.gguf
bun run tauri build --no-bundle
```

The app is `src-tauri/target/release/my-stt.exe`, and it needs the DLLs and the `resources` folder beside it. Choose a speech model inside the app; none are included in this repository.

To keep settings, models and recordings in a `Data` folder next to the app, put a file named `portable` containing `Handy Portable Mode` beside it.

This fork has only been built and tested on Windows 11.

## Troubleshooting

Handy's [troubleshooting guide](https://github.com/cjpais/Handy#troubleshooting) applies here too. Please report problems with this fork here, not to Handy.

## Licence and credit

[MIT](LICENSE), the same as Handy, copyright CJ Pais. Speech recognition runs on [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) and [ggml](https://github.com/ggml-org/ggml). The speech models have their own licences.
