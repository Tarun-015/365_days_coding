function grade(marks) {
    if (marks >= 90) return "A";
    else if (marks >= 75) return "B";
    else if (marks >= 60) return "C";
    return "F";
}

function dayType(day) {
    switch (day.toLowerCase()) {
        case "saturday":
        case "sunday":
            return "weekend";
        case "friday":
            return "the last working day";
        default:
            return "weekday";
    }
}

for (const m of [95, 80, 61, 40]) {
    const status = m >= 60 ? "pass" : "fail";      // ternary operator
    console.log(`${m} -> grade ${grade(m)} (${status})`);
}
for (const d of ["Monday", "Friday", "Sunday"]) {
    console.log(`${d}: ${dayType(d)}`);
}
