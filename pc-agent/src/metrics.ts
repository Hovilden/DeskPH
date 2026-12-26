import { execFile } from "node:child_process";
import { promisify } from "node:util";
import si from "systeminformation";

const execFileAsync = promisify(execFile);

export interface GpuMetrics {
  name: string;
  tempC: number | null;
  loadPercent: number | null;
  memUsedMB: number | null;
  memTotalMB: number | null;
  powerW: number | null;
}

export interface SystemMetrics {
  cpu: {
    loadPercent: number;
    tempC: number | null;
    tempSource: string | null;
  };
  gpu: GpuMetrics | null;
  mem: {
    usedBytes: number;
    totalBytes: number;
    usedPercent: number;
  };
  disk: {
    mount: string;
    usedBytes: number;
    totalBytes: number;
    freeBytes: number;
    usedPercent: number;
  };
  uptimeSeconds: number;
}

let tempCache: { value: number | null; source: string | null; at: number } = {
  value: null,
  source: null,
  at: 0
};

let lhmWarned = false;

export async function collectSystemMetrics(): Promise<SystemMetrics> {
  const [load, mem, filesystems] = await Promise.all([
    si.currentLoad().catch(() => null),
    si.mem().catch(() => null),
    si.fsSize().catch(() => [] as Array<{ mount: string; used: number; size: number; use?: number }>)
  ]);
  const time = si.time();

  const cpuTemp = await getCpuTemperature();
  const gpu = await getGpuMetrics();

  const disk =
    filesystems.find((fs) => /^c:/i.test(fs.mount.replace(/\\$/, ""))) ??
    filesystems[0];

  return {
    cpu: {
      loadPercent: Math.round(load?.currentLoad ?? 0),
      tempC: cpuTemp.value,
      tempSource: cpuTemp.source
    },
    gpu,
    mem: {
      usedBytes: mem?.used ?? 0,
      totalBytes: mem?.total ?? 0,
      usedPercent: mem?.total ? Math.round((mem.used / mem.total) * 100) : 0
    },
    disk: disk
      ? {
          mount: disk.mount,
          usedBytes: disk.used,
          totalBytes: disk.size,
          freeBytes: Math.max(0, disk.size - disk.used),
          usedPercent: Math.round(disk.use ?? 0)
        }
      : { mount: "C:", usedBytes: 0, totalBytes: 0, freeBytes: 0, usedPercent: 0 },
    uptimeSeconds: Math.round(time.uptime ?? 0)
  };
}

async function getGpuMetrics(): Promise<GpuMetrics | null> {
  try {
    const { stdout } = await execFileAsync(
      "nvidia-smi",
      [
        "--query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total,power.draw",
        "--format=csv,noheader,nounits"
      ],
      { timeout: 2500, windowsHide: true }
    );
    const first = stdout
      .split(/\r?\n/)
      .map((line) => line.trim())
      .find(Boolean);
    if (!first) return null;
    const [name, temp, load, memUsed, memTotal, power] = first
      .split(",")
      .map((part) => part.trim());
    const num = (value: string | undefined): number | null => {
      if (!value || value === "N/A") return null;
      const parsed = Number(value);
      return Number.isFinite(parsed) ? parsed : null;
    };
    return {
      name,
      tempC: num(temp),
      loadPercent: num(load),
      memUsedMB: num(memUsed),
      memTotalMB: num(memTotal),
      powerW: num(power)
    };
  } catch {
    return null;
  }
}

async function getCpuTemperature(): Promise<{ value: number | null; source: string | null }> {
  const now = Date.now();
  if (now - tempCache.at < 5000) {
    return { value: tempCache.value, source: tempCache.source };
  }

  let value: number | null = null;
  let source: string | null = null;

  try {
    const temp = await si.cpuTemperature();
    if (typeof temp.main === "number" && temp.main > 0 && temp.main < 110) {
      value = Math.round(temp.main);
      source = "systeminformation";
    }
  } catch {
    // Ignore and try the next provider.
  }

  if (value === null) {
    const lhm = await readLibreHardwareMonitor();
    if (lhm !== null) {
      value = Math.round(lhm);
      source = "LibreHardwareMonitor";
    } else if (!lhmWarned) {
      lhmWarned = true;
      console.warn(
        "[metrics] CPU temp: LibreHardwareMonitor no está disponible en http://127.0.0.1:8085/data.json"
      );
    }
  }

  if (value === null) {
    try {
      const { stdout } = await execFileAsync(
        "powershell.exe",
        [
          "-NoProfile",
          "-Command",
          "(Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature -ErrorAction Stop | Select-Object -ExpandProperty CurrentTemperature) -join ','"
        ],
        { timeout: 2500, windowsHide: true }
      );
      const values = stdout
        .split(",")
        .map((part) => Number(part.trim()))
        .filter((n) => Number.isFinite(n) && n > 0);
      if (values.length) {
        const celsius = Math.max(...values) / 10 - 273.15;
        if (celsius > 15 && celsius < 110) {
          value = Math.round(celsius);
          source = "WMI";
        }
      }
    } catch {
      // No WMI provider on this board.
    }
  }

  tempCache = { value, source, at: now };
  return { value, source };
}

interface LhmNode {
  Text?: string;
  Value?: string;
  Children?: LhmNode[];
}

async function readLibreHardwareMonitor(): Promise<number | null> {
  try {
    const response = await fetch("http://127.0.0.1:8085/data.json", {
      signal: AbortSignal.timeout(900)
    });
    if (!response.ok) return null;
    const data = (await response.json()) as LhmNode;
    const found: number[] = [];
    walkLhm(data, found);
    if (!found.length) return null;
    return Math.max(...found);
  } catch {
    return null;
  }
}

function walkLhm(node: LhmNode, found: number[]): void {
  const text = node.Text ?? "";
  if (/cpu|tctl|tdie|package/i.test(text) && node.Value) {
    const match = node.Value.match(/(-?\d+(?:[.,]\d+)?)\s*°?C/i);
    if (match) {
      const parsed = Number(match[1].replace(",", "."));
      if (Number.isFinite(parsed) && parsed > 15 && parsed < 110) found.push(parsed);
    }
  }
  for (const child of node.Children ?? []) walkLhm(child, found);
}
