
export class WebAudioBridge {
    constructor() {
        this.context = null;
        this.nextTime = 0;
        this.unlocked = false;
        this.available = typeof globalThis !== "undefined"
            && typeof (globalThis.AudioContext || globalThis.webkitAudioContext) === "function";
    }
    unlock() {
        if (!this.available) {
            return false;
        }
        if (this.unlocked && this.context !== null && this.context.state === "running") {
            return true;
        }
        this.unlocked = false;
        const Ctor = globalThis.AudioContext || globalThis.webkitAudioContext;
        if (!Ctor) {
            this.available = false;
            return false;
        }
        try {
            if (this.context === null || this.context.state === "closed") {
                this.context = new Ctor();
                this.nextTime = 0;
            }
            const ctx = this.context;
            if (ctx.state === "running") {
                this.unlocked = true;
                return true;
            }
            if (typeof ctx.resume === "function") {
                const self = this;
                const pending = ctx.resume();
                if (pending && typeof pending.then === "function") {
                    pending.then(
                        function () {
                            if (self.context === ctx && ctx.state === "running") {
                                self.unlocked = true;
                            }
                        },
                        function () {
                            if (self.context === ctx) {
                                self.unlocked = false;
                            }
                        }
                    );
                }
            }
            return this.unlocked;
        } catch (_error) {
            this.unlocked = false;
            return false;
        }
    }
    pushStereo(samples, sample_rate) {
        try {
            const ctx = this.context;
            if (!this.available || ctx === null || ctx.state !== "running") {
                return false;
            }
            if (!(samples instanceof Float32Array)
                || !(sample_rate >= 8000 && sample_rate <= 96000)) {
                return false;
            }
            const frames = Math.floor(samples.length / 2);
            if (frames <= 0) {
                return false;
            }
            const now = ctx.currentTime;
            const lead = 0.5;
            if (!Number.isFinite(this.nextTime)
                || this.nextTime < now
                || this.nextTime > now + lead) {
                this.nextTime = now;
            }
            const start = this.nextTime;
            const buffer = ctx.createBuffer(2, frames, sample_rate);
            const left = buffer.getChannelData(0);
            const right = buffer.getChannelData(1);
            for (let i = 0; i < frames; i += 1) {
                left[i] = samples[i * 2];
                right[i] = samples[i * 2 + 1];
            }
            const source = ctx.createBufferSource();
            source.buffer = buffer;
            source.connect(ctx.destination);
            source.start(start);
            this.nextTime = start + frames / sample_rate;
            return true;
        } catch (_error) {
            return false;
        }
    }
    close() {
        try {
            const ctx = this.context;
            if (ctx !== null && typeof ctx.close === "function") {
                const pending = ctx.close();
                if (pending && typeof pending.catch === "function") {
                    pending.catch(function () {});
                }
            }
        } catch (_error) {
            // Closing the context is best effort.
        }
        this.context = null;
        this.nextTime = 0;
        this.unlocked = false;
    }
}
