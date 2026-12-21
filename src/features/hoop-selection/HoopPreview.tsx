import type { HoopPreset } from "../../domain/hoops";
import type { DesignSize } from "../../utils/geometry";
import { isDesignOverArea } from "../../utils/geometry";

interface HoopPreviewProps {
  hoop: HoopPreset;
  designSize: DesignSize;
  imageUrl: string;
  imageAlt: string;
}

/**
 * Representación proporcional del área útil y del diseño colocado en el centro.
 *
 * Se dibuja únicamente el área útil documentada (sin inventar dimensiones
 * exteriores del bastidor). Si el diseño excede el área, el marco cambia de
 * color y el SVG amplía el lienzo para que el desbordamiento sea visible.
 */
export default function HoopPreview({
  hoop,
  designSize,
  imageUrl,
  imageAlt,
}: HoopPreviewProps) {
  const isOver = isDesignOverArea(designSize, hoop.widthMm, hoop.heightMm);
  const canvasWidthMm = Math.max(hoop.widthMm, designSize.widthMm);
  const canvasHeightMm = Math.max(hoop.heightMm, designSize.heightMm);
  const frameX = (canvasWidthMm - hoop.widthMm) / 2;
  const frameY = (canvasHeightMm - hoop.heightMm) / 2;
  const imageX = (canvasWidthMm - designSize.widthMm) / 2;
  const imageY = (canvasHeightMm - designSize.heightMm) / 2;

  return (
    <div className="hoop-preview">
      <div className="hoop-preview__stage checkerboard">
        <svg
          className="hoop-preview__svg"
          viewBox={`0 0 ${canvasWidthMm} ${canvasHeightMm}`}
          role="img"
          aria-label={`Área útil de ${hoop.name}: ${hoop.widthMm} × ${hoop.heightMm} mm. Diseño colocado: ${designSize.widthMm} × ${designSize.heightMm} mm.`}
          style={{ aspectRatio: `${canvasWidthMm} / ${canvasHeightMm}` }}
        >
          <rect
            className={`hoop-preview__frame${isOver ? " is-over" : ""}`}
            x={frameX}
            y={frameY}
            width={hoop.widthMm}
            height={hoop.heightMm}
          />
          <image
            href={imageUrl}
            x={imageX}
            y={imageY}
            width={designSize.widthMm}
            height={designSize.heightMm}
            preserveAspectRatio="xMidYMid meet"
          />
        </svg>
      </div>
      <div className="hoop-preview__legend">
        <span className="hoop-preview__legend-frame" aria-hidden="true" />
        <span>
          Área útil documentada: {hoop.widthMm} × {hoop.heightMm} mm
        </span>
      </div>
      <p className="visually-hidden">{imageAlt}</p>
    </div>
  );
}
