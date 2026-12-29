// ES modules: the modern standard (also used in browsers). Run with: node eg2.mjs
import describe, { circleArea, PI } from "./geometry.mjs";
import { readFile } from "node:fs/promises";

console.log(describe("circle r=2", circleArea(2)));
console.log("PI imported by name:", PI.toFixed(5));

// Top-level await works in ES modules
const self = await readFile(new URL(import.meta.url), "utf8");
console.log(`This file has ${self.split("\n").length} lines`);
