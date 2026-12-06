// <app> - home landing View render-output tests. Rendered to a string with
// react-dom/server in node (no DOM), so the image loading and hover states do
// not run; the test asserts the composition the landing renders: hero eyebrow
// + deck + CTA pair + readout, card titles/bodies, and the scrim/dissolve
// carriers (backdrop / card-image classes).
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { HomeLandingPage } from "../../../src/views/landings/HomeLandingPage";

function render(): string {
  return renderToString(createElement(HomeLandingPage));
}

describe("home landing view", () => {
  it("renders the hero eyebrow, deck and a primary/secondary CTA pair", () => {
    const html = render();
    expect(html).toContain("Frontend foundation");
    expect(html).toContain("Build faster on a solid frontend foundation.");
    expect(html).toContain("Get started");
    expect(html).toContain("See what is inside");
  });

  it("renders the hero stat readout labels", () => {
    const html = render();
    expect(html).toContain("Domains");
    expect(html).toContain("Layers");
    expect(html).toContain("Charts");
    expect(html).toContain("Motion");
  });

  it("renders a numbered title + body for every card", () => {
    const html = render();
    expect(html).toContain("Ingest");
    expect(html).toContain("Capture leads from every channel into one pipeline.");
    expect(html).toContain("Classify");
    expect(html).toContain("Call");
    expect(html).toContain("Push");
    expect(html).toContain("01");
    expect(html).toContain("04");
  });

  it("renders the backdrop scrim and card-image dissolve carriers", () => {
    const html = render();
    // Backdrop bakes a scrim via the .backdrop class (see styles.css).
    expect(html).toContain('class="backdrop');
    // CardImage carries the bottom-edge dissolve via .card-image.
    expect(html).toContain('class="card-image');
  });

  it("renders every card as a keyboard-activatable button", () => {
    const html = render();
    expect(html).toContain('type="button"');
    expect(html).toContain('class="landing-card"');
  });

  it("renders the premium closing band (photo band + section CTA + eyebrow)", () => {
    const html = render();
    expect(html).toContain('class="photo-band"');
    expect(html).toContain('class="photo-band-content"');
    expect(html).toContain('class="section-cta"');
    expect(html).toContain('class="section-eyebrow"');
    expect(html).toContain("Ready to ship");
    expect(html).toContain("Start on a solid foundation.");
  });
});
