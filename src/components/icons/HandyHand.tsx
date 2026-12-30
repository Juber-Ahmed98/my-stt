/** The app's mark: a sound wave. */
const HandyHand = ({
  width,
  height,
}: {
  width?: number | string;
  height?: number | string;
  // The sidebar passes a className for its icons; the mark ignores it.
  className?: string;
}) => (
  <svg
    width={width || 126}
    height={height || 126}
    viewBox="0 0 64 64"
    className="stroke-text"
    fill="none"
    strokeWidth="5.5"
    strokeLinecap="round"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path d="M12 28v8M22 20v24M32 12v40M42 22v20M52 28v8" />
  </svg>
);

export default HandyHand;
