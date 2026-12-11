const rect = new URLSearchParams(location.search).get("rect");
if (rect) {
  const [x, y, width, height] = rect.split(",").map(Number);
  const target = document.querySelector(".target");
  function placeOutline() {
    const scale = window.devicePixelRatio;
    Object.assign(target.style, {
      position: "absolute",
      left: `${x / scale}px`,
      top: `${y / scale}px`,
      width: `${width / scale}px`,
      height: `${height / scale}px`,
    });
  }
  placeOutline();
  window.addEventListener("resize", placeOutline);
}
