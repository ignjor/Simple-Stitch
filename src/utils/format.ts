import type { ImageFormat, RgbColor } from "../types/image";

export function formatFileSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes < 1024) return `${bytes} B`;
  const kilobytes = bytes / 1024;
  if (kilobytes < 1024) return `${formatDecimal(kilobytes, 1)} KB`;
  return `${formatDecimal(kilobytes / 1024, 2)} MB`;
}

export function formatDecimal(value: number, fractionDigits: number): string {
  return value.toFixed(fractionDigits).replace(".", ",");
}

export function formatMillimeters(value: number): string {
  const rounded = Math.round(value * 10) / 10;
  if (Number.isInteger(rounded)) return `${rounded} mm`;
  return `${formatDecimal(rounded, 1)} mm`;
}

export function formatMillimetersToCentimeters(value: number): string {
  return `${formatDecimal(value / 10, 1)} cm`;
}

export function formatArea(widthMm: number, heightMm: number): string {
  return `${formatMillimeters(widthMm)} × ${formatMillimeters(heightMm)}`;
}

export function formatAreaWithCentimeters(widthMm: number, heightMm: number): string {
  return `${formatArea(widthMm, heightMm)} (${formatMillimetersToCentimeters(widthMm)} × ${formatMillimetersToCentimeters(heightMm)})`;
}

export function formatDimensionsPx(width: number, height: number): string {
  return `${width} × ${height} px`;
}

export function rgbToHex({ r, g, b }: RgbColor): string {
  const hex = (channel: number) =>
    Math.max(0, Math.min(255, Math.round(channel)))
      .toString(16)
      .padStart(2, "0");
  return `#${hex(r)}${hex(g)}${hex(b)}`;
}

export function formatImageFormat(format: ImageFormat): string {
  switch (format) {
    case "png":
      return "PNG";
    case "jpeg":
      return "JPEG";
    case "webp":
      return "WebP";
  }
}

export function formatSignedValue(value: number): string {
  return value > 0 ? `+${value}` : `${value}`;
}
