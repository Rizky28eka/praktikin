/** Format bilangan bulat rupiah, misalnya 150000 menjadi "Rp 150.000". */
export function formatRupiah(amount: number): string {
  if (!Number.isInteger(amount)) {
    throw new Error("Jumlah uang harus bilangan bulat rupiah");
  }
  const sign = amount < 0 ? "-" : "";
  const digits = Math.abs(amount).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return `${sign}Rp ${digits}`;
}
