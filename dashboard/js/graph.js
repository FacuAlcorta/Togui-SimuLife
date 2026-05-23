/**
 * Relationship neural graph using Cytoscape.js.
 * Nodes = avatars or groups.
 * Edges = relationships with color/thickness encoding sentiment.
 */

window.RelationGraph = (() => {
  const container = document.getElementById('cytoscape-container');
  if (!container) return { update: () => {} };

  const cy = cytoscape({
    container,
    style: [
      {
        selector: 'node',
        style: {
          'background-color': '#58a6ff',
          'label': 'data(label)',
          'color': '#c9d1d9',
          'font-size': 7,
          'text-valign': 'bottom',
          'text-margin-y': 3,
          'width': 'data(size)',
          'height': 'data(size)',
          'border-width': 1,
          'border-color': '#30363d',
          'min-zoomed-font-size': 8,
        }
      },
      {
        selector: 'node[type="group"]',
        style: {
          'background-color': '#3fb950',
          'shape': 'diamond',
        }
      },
      {
        selector: 'node[type="dead"]',
        style: { 'background-color': '#30363d', 'opacity': 0.4 }
      },
      {
        selector: 'edge',
        style: {
          'width': 'data(weight)',
          'line-color': 'data(color)',
          'opacity': 0.65,
          'curve-style': 'bezier',
          'target-arrow-shape': 'none',
        }
      },
    ],
    layout: { name: 'cose', animate: false },
    userZoomingEnabled: true,
    userPanningEnabled: true,
    boxSelectionEnabled: false,
  });

  // Mode: 'avatars' or 'groups'
  let mode = 'avatars';
  let lastSnapshot = null;

  document.getElementById('graph-mode')?.addEventListener('change', (e) => {
    mode = e.target.value;
    if (lastSnapshot) rebuildGraph(lastSnapshot);
  });

  document.getElementById('btn-relayout')?.addEventListener('click', () => {
    cy.layout({ name: 'cose', animate: true, animationDuration: 800 }).run();
  });

  function relTypeToColor(relType) {
    switch (relType) {
      case 'Friend': case 'Ally':       return '#3fb950';
      case 'Enemy':  case 'Rival':      return '#f85149';
      case 'Family': case 'Partner':    return '#58a6ff';
      case 'Leader': case 'Subordinate':return '#d29922';
      default:                          return '#8b949e';
    }
  }

  function rebuildGraph(snapshot) {
    cy.startBatch();
    cy.elements().remove();

    if (mode === 'groups' && snapshot.groups?.length > 0) {
      // Group nodes
      snapshot.groups.forEach(g => {
        cy.add({
          data: {
            id: `g${g.id}`,
            label: g.name,
            size: 14 + Math.sqrt(g.size) * 3,
            type: 'group',
          }
        });
      });
      // War edges between groups
      snapshot.groups.forEach(g => {
        (g.at_war_with || []).forEach(rivalId => {
          const edgeId = `war-${Math.min(g.id, rivalId)}-${Math.max(g.id, rivalId)}`;
          if (!cy.getElementById(edgeId).length) {
            cy.add({ data: { id: edgeId, source: `g${g.id}`, target: `g${rivalId}`, color: '#f85149', weight: 2 } });
          }
        });
      });
    } else if (snapshot.avatars?.length > 0) {
      // Limit to 200 avatars for performance
      const sample = snapshot.avatars.slice(0, 200);

      // Avatar nodes
      sample.forEach(av => {
        const hp_ratio = (av.hp ?? 100) / 100;
        cy.add({
          data: {
            id: av.id,
            label: av.name,
            size: 8,
            type: hp_ratio < 0.2 ? 'dead' : 'avatar',
          }
        });
      });

      // Build edges from group membership (same group = ally edge)
      const groupMap = {};
      sample.forEach(av => {
        if (av.group_id != null) {
          if (!groupMap[av.group_id]) groupMap[av.group_id] = [];
          groupMap[av.group_id].push(av.id);
        }
      });

      Object.values(groupMap).forEach(members => {
        for (let i = 0; i < Math.min(members.length, 6); i++) {
          for (let j = i + 1; j < Math.min(members.length, 6); j++) {
            cy.add({
              data: {
                id: `e-${members[i]}-${members[j]}`,
                source: members[i],
                target: members[j],
                color: '#3fb95066',
                weight: 1,
              }
            });
          }
        }
      });
    }

    cy.endBatch();
    cy.layout({ name: 'cose', animate: false, randomize: false }).run();
  }

  function update(snapshot) {
    lastSnapshot = snapshot;
    // Only rebuild every 5 snapshots to avoid layout thrash
    if (!update._counter) update._counter = 0;
    update._counter++;
    if (update._counter % 5 === 1) {
      rebuildGraph(snapshot);
    }
  }

  return { update };
})();
