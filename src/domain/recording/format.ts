const pad = (value: number): string => value.toString().padStart(2, '0');

/** 252000 → « 04:12 », 3723000 → « 1:02:03 ». */
export function formatDuration(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(seconds)}` : `${pad(minutes)}:${pad(seconds)}`;
}

const MEGABYTE = 1024 * 1024;
const GIGABYTE = MEGABYTE * 1024;

/** Taille lisible en unités françaises : « 48 Mo », « 1,2 Go ». */
export function formatFileSize(bytes: number): string {
  if (bytes >= GIGABYTE) return `${(bytes / GIGABYTE).toFixed(1).replace('.', ',')} Go`;
  if (bytes >= MEGABYTE) return `${Math.round(bytes / MEGABYTE)} Mo`;
  return `${Math.max(1, Math.round(bytes / 1024))} Ko`;
}

export function formatResolution(height: number): string {
  return height >= 2160 ? '4K' : `${height}p`;
}

export function formatSeconds(seconds: number): string {
  return `${seconds.toFixed(1).replace('.', ',')} s`;
}
