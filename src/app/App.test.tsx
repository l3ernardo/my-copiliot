import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "./App";

afterEach(cleanup);

describe("App", () => {
  it("renders the non-functional engineering shell", () => {
    render(<App />);

    expect(
      screen.getByRole("heading", { name: "Interview Copilot" }),
    ).toBeDefined();
    expect(
      screen.getByText(
        "Engineering foundation shell. Product capabilities are not enabled.",
      ),
    ).toBeDefined();
  });
});
