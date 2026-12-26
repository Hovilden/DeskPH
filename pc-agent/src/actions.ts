import { execFile, spawn } from "node:child_process";
import path from "node:path";
import { promisify } from "node:util";
import { Config } from "./config";
import { MediaController } from "./media";

const execFileAsync = promisify(execFile);

const VK_VOLUME_MUTE = 0xad;
const VK_VOLUME_DOWN = 0xae;
const VK_VOLUME_UP = 0xaf;

export async function executeAction(
  id: string,
  config: Config,
  media: MediaController
): Promise<{ ok: boolean; error?: string }> {
  try {
    switch (id) {
      case "media_playpause":
        return media.run("playpause");
      case "media_next":
        return media.run("next");
      case "media_prev":
        return media.run("previous");
      case "media_stop":
        return media.run("stop");
      case "volume_up":
        return pressKey(VK_VOLUME_UP);
      case "volume_down":
        return pressKey(VK_VOLUME_DOWN);
      case "mute":
        return pressKey(VK_VOLUME_MUTE);
      case "lock":
        return lockPc();
      case "sleep":
        return sleepPc();
    }

    const tile = config.tiles.find((candidate) => candidate.id === id);
    if (!tile) return { ok: false, error: `Tile no encontrado: ${id}` };
    const action = tile.action;
    if (!action) return { ok: false, error: `El tile ${id} no tiene acción` };

    switch (action.type) {
      case "media":
        return media.run(action.media ?? "playpause");
      case "system":
        if (action.system === "lock") return lockPc();
        if (action.system === "sleep") return sleepPc();
        return { ok: false, error: `Acción de sistema desconocida: ${action.system}` };
      case "launch": {
        if (!action.target) return { ok: false, error: "Falta el ejecutable" };
        return launchDetached(action.target, action.args ?? []);
      }
      case "open_url": {
        if (!action.target) return { ok: false, error: "Falta la URL" };
        return launchDetached("cmd.exe", ["/c", "start", "", action.target]);
      }
      case "shell": {
        if (!action.command) return { ok: false, error: "Falta el comando" };
        return launchDetached("cmd.exe", ["/c", action.command]);
      }
      default:
        return { ok: false, error: `Tipo de acción no soportado: ${action.type}` };
    }
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) };
  }
}

function scriptPath(name: string): string {
  return path.join(__dirname, "..", "scripts", name);
}

async function pressKey(vk: number): Promise<{ ok: boolean; error?: string }> {
  try {
    await execFileAsync(
      "powershell.exe",
      ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", scriptPath("key.ps1"), "-Vk", String(vk)],
      { timeout: 4000, windowsHide: true }
    );
    return { ok: true };
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) };
  }
}

async function lockPc(): Promise<{ ok: boolean; error?: string }> {
  try {
    await execFileAsync("rundll32.exe", ["user32.dll,LockWorkStation"], {
      timeout: 3000,
      windowsHide: true
    });
    return { ok: true };
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) };
  }
}

async function sleepPc(): Promise<{ ok: boolean; error?: string }> {
  try {
    await execFileAsync(
      "powershell.exe",
      [
        "-NoProfile",
        "-Command",
        "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend',$false,$false)"
      ],
      { timeout: 4000, windowsHide: true }
    );
    return { ok: true };
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) };
  }
}

function launchDetached(
  target: string,
  args: string[]
): Promise<{ ok: boolean; error?: string }> {
  return new Promise((resolve) => {
    let settled = false;
    const finish = (result: { ok: boolean; error?: string }): void => {
      if (settled) return;
      settled = true;
      resolve(result);
    };

    try {
      const useShellStart = /\.lnk$/i.test(target);
      const command = useShellStart ? "cmd.exe" : target;
      const commandArgs = useShellStart ? ["/c", "start", "", target] : args;
      const child = spawn(command, commandArgs, {
        detached: true,
        stdio: "ignore",
        windowsHide: true
      });
      child.once("error", (error) => finish({ ok: false, error: error.message }));
      child.unref();
      setTimeout(() => finish({ ok: true }), 300);
    } catch (error) {
      finish({ ok: false, error: error instanceof Error ? error.message : String(error) });
    }
  });
}
