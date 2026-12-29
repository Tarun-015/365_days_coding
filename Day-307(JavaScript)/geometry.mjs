// An ES module used by eg2.mjs
export const PI = Math.PI;

export function circleArea(r) {
    return PI * r * r;
}

export default function describe(shape, area) {
    return `${shape}: ${area.toFixed(2)}`;
}
