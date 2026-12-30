// The app's name, not text to translate.
const NAME = "My STT";

/** The sound wave mark and the app's name. */
const HandyTextLogo = ({
  width,
  height,
  className,
}: {
  width?: number;
  height?: number;
  className?: string;
}) => (
  <svg
    width={width}
    height={height}
    className={className}
    viewBox="0 0 240 64"
    fill="none"
    role="img"
    aria-label={NAME}
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      d="M8 28v8M18 20v24M28 12v40M38 22v20M48 28v8"
      stroke="var(--color-logo-primary)"
      strokeWidth="5.5"
      strokeLinecap="round"
    />
    <text
      x="70"
      y="45"
      textLength="162"
      lengthAdjust="spacingAndGlyphs"
      fontSize="40"
      fontWeight="650"
      fill="var(--color-text)"
    >
      {NAME}
    </text>
  </svg>
);

export default HandyTextLogo;
