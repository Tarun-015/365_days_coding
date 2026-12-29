const { EventEmitter } = require("node:events");

class TrainingJob extends EventEmitter {
    run(epochs) {
        this.emit("start", { epochs });
        let loss = 1.0;
        for (let e = 1; e <= epochs; e++) {
            loss *= 0.7;
            this.emit("epoch", { epoch: e, loss });
            if (loss < 0.1) {
                this.emit("early-stop", { epoch: e });
                break;
            }
        }
        this.emit("done", { finalLoss: loss });
    }
}

const job = new TrainingJob();
job.on("start", ({ epochs }) => console.log(`Training for up to ${epochs} epochs`));
job.on("epoch", ({ epoch, loss }) => console.log(`  epoch ${epoch}: loss ${loss.toFixed(4)}`));
job.once("early-stop", ({ epoch }) => console.log(`  stopped early at epoch ${epoch}`));
job.on("done", ({ finalLoss }) => console.log(`Done, final loss ${finalLoss.toFixed(4)}`));
job.run(10);

// The process object: arguments, environment and exit codes
console.log("\nArguments after the script name:", process.argv.slice(2));
console.log("MODE from the environment:", process.env.MODE ?? "(not set, try: MODE=prod node eg4.js)");
process.on("exit", (code) => console.log(`Exiting with code ${code}`));
process.exitCode = 0;
