<h1 align="center">Mathworks Simulink 2024b - Block Diagram Simulation Environment on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2563eb?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Mathworks Simulink 2024b - block diagram editor, multidomain simulation, state machine editor, solver configuration</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mathworks Simulink 2024b on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Click to Install</h2>

<p align="center">
  <a href="https://sunbharat.github.io/mathworks-simulink-2024b/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Simulink is a block diagram environment for modeling and simulating multidomain dynamic systems.
* Drag blocks from the Library Browser, wire them together, and run a simulation.
* After pressing Run, scopes update live and the Simulation Data Inspector logs every signal.
​
## First 3 clicks

1. Click **Blank Model** on the Start Page to open an empty model canvas.
2. Open the **Library Browser**, drag a Sine Wave block and a Scope block onto the canvas, then connect them.
3. Press **Ctrl+T** (or click **Run**) to start the simulation and watch the Scope trace draw.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New blank model |
| Ctrl+S | Save the current model |
| Ctrl+O | Open an existing model |
| Ctrl+T | Start simulation |
| Ctrl+Shift+T | Stop simulation |
| Ctrl+G | Create a subsystem from selected blocks |
| Ctrl+E | Open the Model Configuration Parameters dialog |
| Ctrl+Z | Undo the last edit |
| Ctrl+Shift+Z | Redo the last edit |
| Ctrl+J | Open the Library Browser |

## Next steps

* **State machine editing** - Add a Stateflow chart block to model discrete states and transitions.
* **Solver tuning** - Open Model Configuration Parameters and try a variable-step solver on your model.
* **Signal logging** - Enable logging on a signal and inspect results in the Simulation Data Inspector.

## FAQ

### How do I connect blocks that are far apart on the canvas?
Hold Ctrl and click the source port, then click the destination port to draw a connection without dragging across the canvas.

### Why does my simulation stop before the configured stop time?
The solver likely hit a zero-crossing or singularity; set a fixed-step solver or reduce the step size in Model Configuration Parameters.

### How do I convert a selection into a reusable subsystem?
Select the blocks, then use Ctrl+G to create a subsystem or "Create Subsystem from Selection" in the right-click menu.

## Notes

Simulink, Stateflow, and MATLAB are trademarks of The MathWorks, Inc. This page is an independent quick-start reference and is not affiliated with or endorsed by MathWorks.

<!-- m:e55b16ce5b -->
