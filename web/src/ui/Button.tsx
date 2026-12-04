import type { ButtonHTMLAttributes } from "react";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  isStrong?: boolean;
  isPill?: boolean;
}

export function Button({ isStrong = false, isPill = false, className = "", type = "button", ...rest }: ButtonProps) {
  const classes = ["button", isStrong ? "button-strong" : "", isPill ? "button-pill" : "", className].filter(Boolean).join(" ");
  return <button type={type} className={classes} {...rest} />;
}
