/** The tray icon, matching src-tauri/resources/tray_*.png; uses currentColor like a macOS template image. */
type TrayIconState = "idle" | "recording" | "transcribing";

const PATHS: Record<TrayIconState, string> = {
  idle: "M8.5 28a3.5 3.5 0 0 1 7 0V36a3.5 3.5 0 0 1 -7 0ZM18.5 20a3.5 3.5 0 0 1 7 0V44a3.5 3.5 0 0 1 -7 0ZM28.5 12a3.5 3.5 0 0 1 7 0V52a3.5 3.5 0 0 1 -7 0ZM38.5 22a3.5 3.5 0 0 1 7 0V42a3.5 3.5 0 0 1 -7 0ZM48.5 28a3.5 3.5 0 0 1 7 0V36a3.5 3.5 0 0 1 -7 0Z",
  recording:
    "M16 1H48A15 15 0 0 1 63 16V48A15 15 0 0 1 48 63H16A15 15 0 0 1 1 48V16A15 15 0 0 1 16 1ZM12.5 29a3.5 3.5 0 0 1 7 0V35a3.5 3.5 0 0 1 -7 0ZM20.5 23a3.5 3.5 0 0 1 7 0V41a3.5 3.5 0 0 1 -7 0ZM28.5 16a3.5 3.5 0 0 1 7 0V48a3.5 3.5 0 0 1 -7 0ZM36.5 24a3.5 3.5 0 0 1 7 0V40a3.5 3.5 0 0 1 -7 0ZM44.5 29a3.5 3.5 0 0 1 7 0V35a3.5 3.5 0 0 1 -7 0Z",
  transcribing:
    "M6.5 32a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0ZM25.5 32a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0ZM44.5 32a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0Z",
};

const TrayIcon = ({
  state,
  size,
}: {
  state: TrayIconState;
  size: number | string;
}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 64 64"
    className="fill-current"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path fillRule="evenodd" d={PATHS[state]} />
  </svg>
);

export default TrayIcon;
