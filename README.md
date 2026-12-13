<h1 align="center">Epanet - Hydraulic Network Simulation on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Epanet - pipe network simulation, water quality modeling, pressure-driven analysis, extended period simulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Epanet on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows Install Guide</h2>

<p align="center">
  <a href="https://elifdubey.github.io/epanet/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Epanet

Epanet is a hydraulic and water quality simulation engine for pressurized pipe networks, developed by the U.S. Environmental Protection Agency (EPA). It computes flows, pressures, tank levels, and constituent concentrations over extended simulation periods, and ships with a Windows GUI for building and running network models.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Any DirectX 9 capable adapter | Dedicated GPU, 1920x1080 display |
| Storage | 250 MB free | 1 GB free SSD space |
| Network size | 100 pipes, 50 nodes | 10,000+ pipes with solver tuning |

## Recipes

### Recipe 1: Build a network from scratch with the drawing tools

Create a small distribution model by placing junctions, reservoirs, and pipes on the map.

1. Open Epanet and choose **File > New**, then set the default pressure units in **Project > Summary**.
2. Select the **Junction** tool, click on the map to place nodes, and use the **Reservoir** tool for the source.
3. Pick the **Pipe** tool, click the start node then the end node, and press **Esc** to end the pipe run.
4. Double-click any element to open its property editor and enter elevation, demand, or diameter.

**Gotcha:** A pipe drawn to the same node twice is rejected silently; check the status bar before assuming the link was created.

### Recipe 2: Import a model from an INP file

Load an existing network exported from another modeling package or a prior Epanet session.
​
1. Choose **File > Open** and set the file type filter to `EPANET Input Files (*.inp)`.
2. Select the `.inp` file and confirm the unit system prompt if it appears.
3. Run **Project > Summary** to verify node and link counts match the source model.
4. Open **View > Data Tables** and sort by elevation to spot any negative or zero values.
​
**Gotcha:** INP files saved in SI units opened with a US-unit project setting will scale diameters and lengths incorrectly; set units before importing.

### Recipe 3: Run an extended period simulation and read the results

Simulate 24 hours of demand and tank operation, then inspect the time series.

1. Open **Analysis > Options**, set the hydraulic time step (for example 1 hour) and total duration (24 hours).
2. Confirm demand patterns are assigned in **Browser > Patterns** for each junction.
3. Click **Analysis > Run** and wait for the solver to finish.
4. Use **Report > Time Series** to plot pressure at a chosen node over the full duration.

**Gotcha:** A zero total duration runs a single steady-state snapshot only; the time series report will show one point.

### Recipe 4: Add chlorine decay and trace water quality

Model residual disinfectant transport through the network over the simulation period.

1. Open **Analysis > Options > Quality** and set the parameter to Chlorine with a bulk decay coefficient.
2. Set the initial concentration at the reservoir by editing its quality property.
3. Run the simulation, then open **Report > Contour** and choose Quality as the variable.
4. Step through time layers to see the chlorine front move through the pipes.

**Gotcha:** Quality results lag behind hydraulics; allow several time steps before judging decay, or set a longer total duration.

### Recipe 5: Switch to pressure-driven analysis for a failing network

Diagnose demand shortfalls when pressures drop below the required service level.

1. Open **Analysis > Options > Hydraulics** and enable pressure-driven demand.
2. Enter the required pressure and minimum pressure thresholds in the demand model fields.
3. Run the simulation and open **Report > Status** to find nodes with reduced delivered demand.
4. Compare delivered versus requested demand in the data table to size a booster or main upgrade.

**Gotcha:** Pressure-driven demand requires a demand model; without one, low-pressure nodes report zero flow instead of a partial shortfall.

### Recipe 6: Export results and a schematic for a report

Produce a shareable map image and a CSV of node pressures for documentation.

1. Open **Report > Full** and select the node and link variables you need.
2. Use **File > Export > Map** to save the network view as an image file.
3. Choose **Report > Tables** and export the pressure and flow data to CSV.
4. Paste the CSV into your report and caption the exported schematic with the run timestamp.

**Gotcha:** Map exports use the current zoom and layer visibility; hidden labels or a zoomed viewport will be missing from the saved image.
​
## FAQ

### Can Epanet model tanks that fill and drain over a multi-day period?

Yes. Set the total duration in **Analysis > Options** to the full period and the tank levels evolve according to inflow and outflow. Verify the tank's minimum and maximum levels are set, or the solver will clamp at defaults.

### How do I change the units of an existing model?

Use **Project > Summary** to switch the unit system, then review diameters, lengths, and elevations in the data tables. Epanet converts stored values, but text entered in patterns and curves is not rescaled.

### Why does my simulation stop before the total duration?

The solver halts on hydraulic instability or an unreachable convergence tolerance. Open the status report, check for disconnected nodes or closed links, and relax the accuracy setting in **Analysis > Options > Hydraulics**.

### Can I run Epanet without the graphical interface?

Yes. The Epanet engine is also distributed as a command-line toolkit and a shared library, so you can call it from scripts or batch files against the same INP files the GUI uses.

## Notes

Epanet is developed and distributed by the U.S. Environmental Protection Agency. Windows is a trademark of Microsoft Corporation. All other product and company names mentioned are the property of their respective owners.

<!-- m:e4bed1cdbb -->
