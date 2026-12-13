<h1 align="center">Vuo - Node-Based Interactive Visual Composition for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat&labelColor=555" alt="Release v1.0"></p>
​
<p align="center"><i>Vuo - node-based composition, live rendering, video visuals, patch graph</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vuo on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Windows 10/11 Download</h2>

<p align="center">
  <a href="https://ercanlewis.github.io/vuo/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vuo

Vuo is a node-based composition environment from Kosada for building interactive visuals. You wire patches into a graph, and the composition renders live to a window, a screen, or a video stream.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.1 capable | OpenGL 4.1 capable, dedicated GPU |
| Storage | 500 MB free | 2 GB free for compositions and exports |
| Composition | Window output at 1280x720 | Real-time at 1920x1080 with live video input |

## Recipes
​
### Recipe 1: Build a first live composition

Wire a generator patch into a window so the graph renders in real time.

1. Open Vuo and choose **File > New Composition**.
2. Drag a **Make Color Image** patch from the patch library onto the canvas.
3. Drag a **Render Image to Window** patch onto the canvas and connect the image output to its image input.
4. Click **Run Composition** in the toolbar and adjust the color input to watch the window update live.

**Gotcha:** A patch with an unconnected required input turns red and the composition will not run until every port is satisfied.

### Recipe 2: Export a composition as a movie file

Record the rendered output to an H.264 file for delivery.

1. Open the finished composition and choose **File > Export > Movie**.
2. Set the resolution and frame rate in the export dialog, matching your composition's window size.
3. Pick an output path and file name, then click **Export**.
4. Let the composition run to its end time; Vuo writes frames until the timeline finishes.

**Gotcha:** Export renders in offline time, so any patch that depends on live input such as a camera or audio will record nothing useful.

### Recipe 3: Feed live camera video into the graph

Route a webcam feed through image patches for processing.

1. Add a **Receive Camera Image** patch and pick your webcam from its device input.
2. Connect its image output to a **Blur Image** patch, then into **Render Image to Window**.
3. Run the composition and tune the blur radius input while watching the window.

**Gotcha:** Only one application can hold a webcam at a time, so close Vuo before starting another app that needs the same device.

### Recipe 4: Save a reusable preset of patch values

Capture tuned input values so a composition opens with the same look.

1. Adjust the inputs you want to keep, such as color, blur radius, and position.
2. Choose **Edit > Save Preset** and give the preset a name.
3. Confirm the preset appears in the composition's preset list.
4. Reopen the composition later and select the preset to restore the values.

**Gotcha:** Presets store input values only, so changing patch connections after saving a preset can leave it inapplicable.

### Recipe 5: Publish a composition as a standalone app

Package a composition so someone without Vuo can run it.

1. Open the composition and choose **File > Export > App**.
2. Select the target platform and output folder in the export dialog.
3. Optionally enable the full-screen option for a kiosk-style launch.
4. Click **Export** and test the resulting executable on a clean machine.

**Gotcha:** The exported app bundles the Vuo runtime at the exported version, so rebuild it after updating Vuo to pick up fixes.

### Recipe 6: Drive visuals from live audio levels

Map microphone amplitude to a visual parameter.

1. Add an **Receive Amplitude** patch and select your input device.
2. Connect its amplitude output to the scale or size input of a **Make Image** patch.
3. Route the result into **Render Image to Window** and run the composition.
4. Speak or play audio and watch the visual respond.

**Gotcha:** Amplitude arrives per audio buffer, so smooth it with a **Smooth Value** patch or the visuals will jitter.

## FAQ

### Does Vuo export compositions that run without Vuo installed?

Yes. The **Export > App** option bundles the runtime, so the exported executable runs on a machine without Vuo, provided the target OS and graphics driver meet the composition's needs.

### Can Vuo take input from more than one camera at once?
​
Each **Receive Camera Image** patch binds one device. Add a separate patch per camera, but note that many webcams and drivers refuse to share a device across processes.

### What image and video formats can Vuo read and write?

Vuo handles common image formats such as PNG and JPEG, and exports H.264 video through the movie export dialog. Live streams can be routed to a window, a screen, or a video output patch.

### How do I find patches for a task I have in mind?

Use the patch library search field and type a keyword such as "blur" or "audio". Patches are grouped by category, and hovering a patch shows its port descriptions.

## Notes

Vuo is developed by Kosada. Windows, OpenGL, and H.264 are names owned by their respective holders; Vuo is not affiliated with Microsoft. Feature names and menu paths follow the current Vuo release and may shift between versions.

<!-- m:a03fb32fa9 -->
