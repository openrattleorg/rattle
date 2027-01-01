# ui-charts

Line, bar, stacked bar, pie, histogram, area, sparkline, scatter, log-line, time line and heat map charts, drawn as SVG from plain data. A chart is an element tree of [`ui`](../ui/README.md): a page made on a server has it without any script, and every renderer shows it.

## Use

```rust
use ui_charts::{Chart, Scatter, SparklineWords, Words};

let words = Words {
    number: &|number| format!("{number}"),
    percent: &|share| format!("{:.0}%", share * 100.0),
    label: "Month",
    share: "Share",
    missing: "No data",
};
let chart = Chart::new("sales", "Sales", &["Jan", "Feb", "Mar"])
    .series("Tea", &[Some(3.0), None, Some(5.0)])
    .series("Milk", &[Some(1.0), Some(-2.0), Some(4.0)]);
let lines = chart.line(&words)?;
let bars = chart.bar(&words)?;
let stacked = chart.stacked_bar(&words)?;
let ranges = Words { label: "Range", ..words };
let histogram = chart.histogram(&ranges)?;
let areas = chart.area(&words)?;
let spark = SparklineWords { first: "First", last: "Last", lowest: "Lowest", highest: "Highest" };
let sparkline = chart.sparkline(&words, &spark)?;
let points = Scatter::new("hw", "Height and weight", "Height", "Weight")
    .series("Team A", &[(Some(1.6), Some(60.0)), (Some(1.8), Some(80.0))])
    .series("Team B", &[(Some(1.7), Some(70.0)), (None, Some(65.0))]);
let scatter = points.scatter(&words)?;
let growth = Chart::new("growth", "Growth", &["Jan", "Feb", "Mar"])
    .series("Users", &[Some(10.0), Some(100.0), Some(1_000.0)]);
let log_lines = growth.log_line(&words)?;
let timed = Chart::new("temp", "Temperature", &["09:00", "10:00", "12:00"])
    .series("Users", &[Some(10.0), Some(100.0), Some(1_000.0)]);
let timeline = timed.time_line(&[0, 3_600, 10_800], &words)?;
let heat = chart.heatmap(&words)?;
```

## What it does

| File | What it holds |
|---|---|
| [`src/lib.rt`](src/lib.rt) | `Chart`: the labels and series, the title, the legend and the table |
| [`src/scale.rt`](src/scale.rt) | `Scale`: round numbers around the data, also for no number, one number, and very large or nearly equal ones |
| [`src/line.rt`](src/line.rt) | Lines with a mark at each number; a missing value leaves a gap |
| [`src/bar.rt`](src/bar.rt) | Bars side by side, and stacked bars with positive parts up and negative parts down, always from zero |
| [`src/pie.rt`](src/pie.rt) | The first series as shares of a whole; what is missing, zero or negative gets no slice |
| [`src/histogram.rt`](src/histogram.rt) | Counts of measurements in shared, round ranges; missing measurements do not count |
| [`src/area.rt`](src/area.rt) | Filled areas under a line, down to zero; a missing value leaves a gap |
| [`src/sparkline.rt`](src/sparkline.rt) | A small line without axes, beside a number in a table |
| [`src/scatter.rt`](src/scatter.rt) | Points at pairs of numbers; both axes are number scales, and series differ by mark |
| [`src/log_line.rt`](src/log_line.rt) | Lines on a logarithmic scale; marks at powers of ten, zero and negative numbers give a clear error |
| [`src/time.rt`](src/time.rt) | Lines placed by their time; marks at round minutes, hours, days, months or years |
| [`src/heatmap.rt`](src/heatmap.rt) | A grid of shaded cells, one for each series and label; a missing value is left clear |
| [`src/draw.rt`](src/draw.rt) | Marks, dashes, hatching and the axis |
| `src/tests.rt` and [`src/tests/`](src/tests/) | The tests |

- **Histogram ranges.** `[a, b)` counts a measurement equal to `a` in that range and one equal to `b` in the next. The last range also counts its upper edge (`[a, b]`). The drawing, legend and table use the same per-series counts; a series with no measurements shows the missing-data text.
- **Without colours.** Lines differ by their marks and dashes, bars and slices by their hatching. Heat maps differ by shade. Everything is drawn in `currentColor`; to add colours, set `color` on `[data-series="0"]`, `[data-series="1"]` and so on. Heat maps use a single shade scale for all rows, so colour the whole chart with `[data-chart="heatmap"]` rather than per-series colours.
- **For a screen reader.** The drawing and the legend are hidden from it. It gets a table with the same numbers, which the eye does not see.
- **Words.** Numbers, percentages and headings are written by the app, in the user's language.
- **Room.** A chart takes the width it gets and keeps its proportions (`size`). Labels are left out evenly when there is less than 72 units for each. The width of text is not measured, so a longer label can still touch the next one.

## Tests

`stack/test.sh ui-charts` runs them. `stack/controls.py ui-charts` breaks each behaviour on purpose and checks that exactly its test fails.
