const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { test } = require("node:test");
const { runInNewContext } = require("node:vm");

const source = readFileSync(join(__dirname, "../web/breathing.js"), "utf8");

function setup(mode) {
  const attributes = new Map(Object.entries({
    x: 24, y: 24, width: 432, height: 232, rx: 12, "stroke-width": 3,
  }));
  const callbacks = [];
  const rect = {
    getAttribute: name => attributes.get(name),
    setAttribute: (name, value) => attributes.set(name, value),
  };
  const state = {
    attributes,
    document: {
      querySelector: () => ({
        querySelector: () => rect,
        animate: (frames, options) => { state.animation = { frames, options }; },
      }),
    },
  };
  runInNewContext(source, {
    URLSearchParams,
    location: { search: `?mode=${mode}` },
    document: state.document,
    requestAnimationFrame: callback => callbacks.push(callback),
  });
  state.frame = time => callbacks.shift()(time);
  state.frame(0);
  return state;
}

test("the two animations use the same scale, period and center", () => {
  const css = setup("transform").animation;
  assert.equal(css.options.duration, 2600);
  assert.equal(css.options.easing, "linear");
  assert.equal(css.options.iterations, Infinity);
  const scales = Array.from(css.frames, frame => Number(frame.transform.slice(6, -1)));
  const svg = setup("redraw");
  for (const ms of [0, 325, 650, 1300, 1950, 2599, 2600]) {
    svg.frame(ms);
    const position = (ms % 2600) / 2600 * (scales.length - 1);
    const index = Math.floor(position);
    const scale = scales[index] + (scales[index + 1] - scales[index]) * (position - index);
    assert.ok(Math.abs(svg.attributes.get("width") - 432 * scale) < 1e-8);
    assert.ok(Math.abs(svg.attributes.get("x") + svg.attributes.get("width") / 2 - 240) < 1e-8);
    assert.ok(Math.abs(svg.attributes.get("y") + svg.attributes.get("height") / 2 - 140) < 1e-8);
    assert.equal(svg.attributes.get("stroke-width"), 3 * scale);
  }
});

test("static mode signals readiness without starting an animation", () => {
  const state = setup("static");
  assert.equal(state.animation, undefined);
  assert.equal(state.document.title, "breathing-ready:static");
  assert.equal(state.attributes.get("width"), 432);
});
