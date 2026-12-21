import { useEffect, useState } from "react";

interface DimensionFieldProps {
  id: string;
  label: string;
  valueMm: number;
  onCommit: (valueMm: number) => void;
}

/**
 * Campo numérico en milímetros con texto local para permitir edición fluida.
 * Solo propaga valores positivos y finitos; al perder el foco normaliza el texto.
 */
export default function DimensionField({
  id,
  label,
  valueMm,
  onCommit,
}: DimensionFieldProps) {
  const [text, setText] = useState(formatValue(valueMm));

  useEffect(() => {
    setText(formatValue(valueMm));
  }, [valueMm]);

  function handleChange(nextText: string) {
    setText(nextText);
    const parsed = Number(nextText.replace(",", "."));
    if (Number.isFinite(parsed) && parsed > 0) {
      onCommit(parsed);
    }
  }

  return (
    <div className="field">
      <label className="field__label" htmlFor={id}>
        {label}
      </label>
      <div className="dimension-field">
        <input
          id={id}
          className="input"
          type="number"
          inputMode="decimal"
          min={0.1}
          step={0.1}
          value={text}
          onChange={(event) => handleChange(event.target.value)}
          onBlur={() => setText(formatValue(valueMm))}
        />
        <span className="dimension-field__unit" aria-hidden="true">
          mm
        </span>
      </div>
    </div>
  );
}

function formatValue(valueMm: number): string {
  const rounded = Math.round(valueMm * 10) / 10;
  return Number.isInteger(rounded) ? `${rounded}` : rounded.toFixed(1);
}
