const button = document.querySelector("button");
const counter = document.querySelector("output");
let clicks = 0;

button.addEventListener("click", () => {
  counter.value = String(++clicks);
});
