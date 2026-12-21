interface SliderFieldProps {
  id: string;
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  disabled?: boolean;
  hint?: string;
  formatValue?: (value: number) => string;
  onChange: (value: number) => void;
}

/**
 * Slider accesible con etiqueta, valor visible y soporte de teclado.
 * Reutiliza las clases de campos del sistema visual (`.field`, `.slider`).
 */
export default function SliderField({
  id,
  label,
  value,
  min,
  max,
  step = 1,
  disabled = false,
  hint,
  formatValue,
  onChange,
}: SliderFieldProps) {
  const displayValue = formatValue ? formatValue(value) : `${value}`;

  return (
    <div className="field slider-field">
      <div className="slider-field__head">
        <label className="field__label" htmlFor={id}>
          {label}
        </label>
        <output className="slider-field__value" htmlFor={id}>
          {displayValue}
        </output>
      </div>
      <input
        id={id}
        className="slider"
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        aria-valuetext={displayValue}
        onChange={(event) => onChange(Number(event.target.value))}
      />
      {hint && <p className="field__hint">{hint}</p>}
    </div>
  );
}
