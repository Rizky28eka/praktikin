<script lang="ts">
  import { formatRupiah } from "./lib/format";

  const contohTarif = formatRupiah(150000);
</script>

<main>
  <h1>Praktikin</h1>
  <p>Kerangka aplikasi desktop praktik dokter. Fitur belum diimplementasikan.</p>
  <p>Contoh format uang: {contohTarif}</p>
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    max-width: 40rem;
    margin: 3rem auto;
    padding: 0 1rem;
  }
</style>
