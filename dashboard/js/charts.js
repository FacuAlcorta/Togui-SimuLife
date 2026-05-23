/**
 * Statistics charts using Chart.js.
 * Population, births/deaths, groups, resources over time.
 */

window.Charts = (() => {
  const MAX_POINTS = 80;

  const chartDefaults = {
    type: 'line',
    options: {
      responsive: true,
      maintainAspectRatio: true,
      animation: false,
      plugins: { legend: { display: false } },
      scales: {
        x: { display: false },
        y: {
          grid: { color: '#21262d' },
          ticks: { color: '#8b949e', font: { size: 10 } },
        }
      },
      elements: { point: { radius: 0 }, line: { tension: 0.3 } }
    }
  };

  function makeChart(id, color, label) {
    const ctx = document.getElementById(id);
    if (!ctx) return null;
    return new Chart(ctx, {
      ...chartDefaults,
      data: {
        labels: [],
        datasets: [{
          label,
          data: [],
          borderColor: color,
          backgroundColor: color + '22',
          fill: true,
          borderWidth: 1.5,
        }]
      }
    });
  }

  function makeMultiChart(id, datasets) {
    const ctx = document.getElementById(id);
    if (!ctx) return null;
    return new Chart(ctx, {
      ...chartDefaults,
      options: {
        ...chartDefaults.options,
        plugins: { legend: { display: true, labels: { color: '#8b949e', font: { size: 9 }, boxWidth: 10 } } }
      },
      data: {
        labels: [],
        datasets: datasets.map(d => ({
          label: d.label,
          data: [],
          borderColor: d.color,
          backgroundColor: d.color + '22',
          fill: false,
          borderWidth: 1.5,
        }))
      }
    });
  }

  const chartPop       = makeChart('chart-population', '#58a6ff', 'Population');
  const chartGroups    = makeChart('chart-groups', '#3fb950', 'Groups');
  const chartVitals    = makeMultiChart('chart-vitals', [
    { label: 'Births', color: '#3fb950' },
    { label: 'Deaths', color: '#f85149' },
  ]);

  // Track cumulative event counts
  let births = 0, deaths = 0;

  function push(chart, label, ...values) {
    chart.data.labels.push(label);
    values.forEach((v, i) => chart.data.datasets[i].data.push(v));
    if (chart.data.labels.length > MAX_POINTS) {
      chart.data.labels.shift();
      chart.data.datasets.forEach(d => d.data.shift());
    }
    chart.update('none');
  }

  function updateFromSnapshot(snapshot) {
    const label = `Y${snapshot.year?.toFixed(1) ?? '?'}`;
    if (chartPop)    push(chartPop,    label, snapshot.population ?? 0);
    if (chartGroups) push(chartGroups, label, snapshot.group_count ?? 0);
  }

  function updateFromEvent(event) {
    if (event.kind === 'ChildBorn') births++;
    if (event.kind === 'AvatarDied') deaths++;
    if (chartVitals) {
      chartVitals.data.labels.push('');
      chartVitals.data.datasets[0].data.push(births);
      chartVitals.data.datasets[1].data.push(deaths);
      if (chartVitals.data.labels.length > MAX_POINTS) {
        chartVitals.data.labels.shift();
        chartVitals.data.datasets.forEach(d => d.data.shift());
      }
      chartVitals.update('none');
    }
  }

  return { updateFromSnapshot, updateFromEvent };
})();
