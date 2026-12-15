import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import App from "./App";

describe("FluxGet application shell", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  afterEach(() => {
    cleanup();
    document.documentElement.removeAttribute("data-theme");
  });

  it("navigates to a download section and marks it as current", () => {
    render(<App />);
    const navigation = screen.getByRole("navigation", {
      name: "Main navigation",
    });

    fireEvent.click(
      within(navigation).getByRole("button", { name: "All downloads" }),
    );

    expect(
      screen.getByRole("heading", { name: "Your download list is clear" }),
    ).toBeInTheDocument();
    expect(
      within(navigation).getByRole("button", { name: "All downloads" }),
    ).toHaveAttribute("aria-current", "page");
  });

  it("persists the selected theme across app mounts", () => {
    render(<App />);
    fireEvent.click(
      screen.getByRole("button", { name: "Switch to light theme" }),
    );

    expect(document.documentElement).toHaveAttribute("data-theme", "light");
    expect(window.localStorage.getItem("fluxget-theme")).toBe("light");

    cleanup();
    render(<App />);
    expect(
      screen.getByRole("button", { name: "Switch to dark theme" }),
    ).toBeInTheDocument();
  });

  it("opens the download form and rejects unsupported protocols", () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "New download" }));

    expect(
      screen.getByRole("dialog", { name: "Add a download" }),
    ).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Download URL"), {
      target: { value: "ftp://example.com/file.zip" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Choose location" }));

    expect(screen.getByRole("alert")).toHaveTextContent(
      "Only HTTP and HTTPS download links are supported.",
    );
  });
});
