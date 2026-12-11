const mode = new URLSearchParams(location.search).get("mode");
const outline = document.querySelector("svg");
const rect = outline.querySelector("rect");
const period = 2600;
const segments = 20;
const scales = Array.from({ length: segments + 1 }, (_, index) =>
  1 + 0.035 * (1 - Math.cos(2 * Math.PI * index / segments)) / 2
);
const original = Object.fromEntries(
  ["x", "y", "width", "height", "rx", "stroke-width"].map(name => [name, Number(rect.getAttribute(name))])
);

function redraw(scale) {
  const width = original.width * scale;
  const height = original.height * scale;
  rect.setAttribute("x", original.x + (original.width - width) / 2);
  rect.setAttribute("y", original.y + (original.height - height) / 2);
  rect.setAttribute("width", width);
  rect.setAttribute("height", height);
  rect.setAttribute("rx", original.rx * scale);
  rect.setAttribute("stroke-width", original["stroke-width"] * scale);
}

requestAnimationFrame(start => {
  if (mode === "transform") {
    outline.animate(scales.map(scale => ({ transform: `scale(${scale})` })), {
      duration: period,
      iterations: Infinity,
      easing: "linear",
    });
  } else if (mode === "redraw") {
    function frame(timestamp) {
      const position = ((timestamp - start) % period) / period * segments;
      const index = Math.floor(position);
      const scale = scales[index] + (scales[index + 1] - scales[index]) * (position - index);
      redraw(scale);
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  } else if (mode !== "static") {
    throw new Error(`Unknown outline mode: ${mode}`);
  }
  document.title = `breathing-ready:${mode}`;
});
