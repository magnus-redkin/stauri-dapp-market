<script>
  // The Market page, as Stauri shows it today: the same six columns and the same
  // number formats. Data comes from the host at /api/market, which is the plugin's
  // `market_list` output.
  let coins = $state([]);
  let isLoading = $state(true);
  let error = $state('');

  async function load() {
    isLoading = true;
    error = '';
    try {
      // Same-origin bridge: Stauri serves the module behind POST api/call. The dev host
      // implements the same endpoint, so the page is identical in both.
      const res = await fetch('api/call', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ function: 'market_list', input: '' }),
      });
      const body = await res.json();
      if (!res.ok || (body && body.error)) {
        throw new Error(body && body.error ? body.error : `HTTP ${res.status}`);
      }
      coins = body;
    } catch (e) {
      error = String(e);
    } finally {
      isLoading = false;
    }
  }

  load();

  function formatUsd(n) {
    if (n >= 1_000_000_000) return `$${(n / 1_000_000_000).toFixed(2)}B`;
    if (n >= 1_000_000) return `$${(n / 1_000_000).toFixed(2)}M`;
    return `$${n.toLocaleString('en-US', { maximumFractionDigits: 2 })}`;
  }
</script>

<main>
  <h1>Market</h1>

  {#if isLoading}
    <p class="muted">Loading market data...</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else}
    <div class="table-wrap">
      <table>
        <thead>
          <tr>
            <th class="num">#</th>
            <th>Token</th>
            <th class="num">Price</th>
            <th class="num">24hr</th>
            <th class="num">24hr Volume</th>
            <th class="num">Market Cap</th>
          </tr>
        </thead>
        <tbody>
          {#each coins as coin, i (coin.id)}
            <tr>
              <td class="num muted">{i + 1}</td>
              <td>
                <div class="token">
                  <img src={coin.image} alt={coin.symbol} width="32" height="32" />
                  <div>
                    <div class="name">{coin.name}</div>
                    <div class="symbol">{coin.symbol.toUpperCase()}</div>
                  </div>
                </div>
              </td>
              <td class="num mono">{formatUsd(coin.current_price)}</td>
              <td class="num mono {coin.price_change_percentage_24h !== null && coin.price_change_percentage_24h >= 0 ? 'up' : 'down'}">
                {#if coin.price_change_percentage_24h !== null}
                  {coin.price_change_percentage_24h >= 0 ? '▲' : '▼'}
                  {Math.abs(coin.price_change_percentage_24h).toFixed(2)}%
                {:else}
                  —
                {/if}
              </td>
              <td class="num mono muted">{formatUsd(coin.total_volume)}</td>
              <td class="num mono">{formatUsd(coin.market_cap)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</main>
