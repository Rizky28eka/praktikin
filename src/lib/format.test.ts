import { describe, expect, it } from "vitest";
import { formatRupiah } from "./format";

describe("formatRupiah", () => {
  it("memformat dengan pemisah ribuan", () => {
    expect(formatRupiah(150000)).toBe("Rp 150.000");
    expect(formatRupiah(0)).toBe("Rp 0");
  });
  it("menangani angka negatif", () => {
    expect(formatRupiah(-2500)).toBe("-Rp 2.500");
  });
  it("menolak pecahan", () => {
    expect(() => formatRupiah(10.5)).toThrow();
  });
});
