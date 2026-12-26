import { execFile } from "node:child_process";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

export interface BatteryInfo {
  level: number | null;
  temperatureC: number | null;
  charging: boolean | null;
}

export class AdbBridge {
  readonly adbPath: string;

  constructor(adbPath = "adb") {
    this.adbPath = adbPath;
  }

  async run(args: string[], timeout = 5000): Promise<string> {
    const { stdout } = await execFileAsync(this.adbPath, args, {
      timeout,
      windowsHide: true,
      maxBuffer: 4 * 1024 * 1024
    });
    return stdout;
  }

  async hasDevice(): Promise<boolean> {
    try {
      const output = await this.run(["devices"], 4000);
      return output
        .split(/\r?\n/)
        .slice(1)
        .some((line) => /\tdevice\s*$/.test(line.trim()) || /\tdevice\s+/.test(line));
    } catch {
      return false;
    }
  }

  async isAppInstalled(): Promise<boolean> {
    try {
      const output = await this.run(["shell", "pm", "path", "com.lolmy.streamdeck"], 4000);
      return output.includes("package:");
    } catch {
      return false;
    }
  }

  async ensureForward(port: number, devicePort: number): Promise<void> {
    const spec = `tcp:${port}`;
    const deviceSpec = `tcp:${devicePort}`;
    try {
      await this.run(["forward", spec, deviceSpec], 4000);
    } catch {
      try {
        await this.run(["forward", "--remove", spec], 3000);
      } catch {
        // Nothing to remove.
      }
      await this.run(["forward", spec, deviceSpec], 4000);
    }
  }

  async launchApp(): Promise<void> {
    await this.run(
      ["shell", "am", "start", "-n", "com.lolmy.streamdeck/.MainActivity"],
      6000
    );
  }

  async battery(): Promise<BatteryInfo> {
    try {
      const output = await this.run(["shell", "dumpsys", "battery"], 4000);
      const read = (key: string): string | null => {
        const match = output.match(new RegExp(`${key}:\\s*([^\\r\\n]+)`));
        return match ? match[1].trim() : null;
      };
      const level = Number(read("level"));
      const temp = Number(read("temperature"));
      const status = Number(read("status"));
      return {
        level: Number.isFinite(level) ? level : null,
        temperatureC: Number.isFinite(temp) ? temp / 10 : null,
        charging: status === 2 || status === 5
      };
    } catch {
      return { level: null, temperatureC: null, charging: null };
    }
  }
}
