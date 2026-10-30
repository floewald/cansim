// Real React workspace with controlled native snapshots; filtering must remain local.
const assert = require('node:assert/strict');
const {harness, snapshot, fixture} = require('./virtual-workspace-shared.cjs');

(async () => {
  const h = harness();
  const observed = snapshot(4, {...fixture.observed, totalObservations:'70', omittedObservations:'64'});
  const original = JSON.stringify(observed);
  let projectionRevision = '4';
  h.on('get_virtual_arxml_selection', () => ({revision:'1', digest:'abc', channelPath:'/servo'}));
  h.on('project_virtual_arxml', () => ({instanceId:'desktop-instance', token:'1', revision:projectionRevision,
    selectionRevision:'1', digest:'abc', channelPath:'/servo', omittedObservations:'64', rows:[
      {sequence:'19', atNs:'100000000', decode:{kind:'decoded', messageName:'ServoCommand', samples:[{name:'CommandFlags',rawValue:'1',enumLabel:'Enable command'}]}},
      {sequence:'23', atNs:'100000000', decode:{kind:'decoded', messageName:'ServoStatus', samples:[{name:'ModelPosition',rawValue:'8',enumLabel:null}]}}
    ]}));
  h.setCurrent(observed); await h.mount();
  assert.match(h.text(), /6 of 6 loaded observations/);
  assert.match(h.text(), /64 earlier observations omitted/);
  const before = h.calls.length;
  await h.click('Inspect virtual raw frame 23');
  await h.change('INPUT', 'Filter loaded raw table by CAN ID', '0x100');
  assert.match(h.text(), /5 of 6 loaded observations/);
  assert.match(h.text(), /only filters the raw table.*ARXML interpretation.*unfiltered/i);
  const arxmlText = h.node('SECTION', 'ARXML virtual trace').textContent;
  assert.match(arxmlText, /ServoCommand.*CommandFlags/);
  assert.match(arxmlText, /ServoStatus.*ModelPosition/, 'the different-ID decoded row remains visible and clearly unfiltered');
  assert.throws(() => h.node('BUTTON', 'Inspect virtual raw frame 23'));
  assert.match(h.text(), /Selected raw #23.*hidden by.*filter/i);
  assert.match(h.node('SECTION', 'Raw trace pane').textContent, /Selected raw #23.*hidden by.*filter/i);
  assert.match(h.text(), /Selected frame #23/); // Inspector retains original selection.
  assert.equal(h.props('BUTTON', 'Inspect virtual raw frame 19')['aria-pressed'], false);
  assert.equal(h.calls.length, before, 'selection and filter never invoke the owner');
  assert.equal(JSON.stringify(observed), original, 'filter does not mutate the source snapshot');

  for (const commandId of ['256', '0X100', '000256']) {
    await h.change('INPUT', 'Filter loaded raw table by CAN ID', commandId);
    assert.match(h.text(), /5 of 6 loaded observations/, commandId);
  }

  await h.change('INPUT', 'Filter loaded raw table by CAN ID', '257');
  assert.match(h.text(), /1 of 6 loaded observations/);
  assert.equal(h.props('BUTTON', 'Inspect virtual raw frame 23')['aria-pressed'], true);
  assert.throws(() => h.node('BUTTON', 'Inspect virtual raw frame 19'));
  await h.change('INPUT', 'Filter loaded raw table by CAN ID', '0x7ff');
  assert.match(h.text(), /0 of 6 loaded observations/);
  assert.match(h.text(), /No loaded observations match/i);
  for (const invalid of ['0x', '1.0', '-1', '0x800', '2048', '0x100x', 'Infinity']) {
    await h.change('INPUT', 'Filter loaded raw table by CAN ID', invalid);
    assert.match(h.text(), /Enter a standard CAN ID/i, invalid);
    assert.match(h.text(), /0 of 6 loaded observations/, invalid);
  }
  await h.change('INPUT', 'Filter loaded raw table by CAN ID', '0x100');
  const next = snapshot(5, {...observed, observations:[...observed.observations,
    {sequence:'24', atNs:'120000000', identifier:256, data:[1, 2, 3]}], totalObservations:'71'});
  projectionRevision = '5'; h.setCurrent(next); await h.tick();
  assert.match(h.text(), /6 of 7 loaded observations/);
  assert.ok(h.node('BUTTON', 'Inspect virtual raw frame 24'));
  assert.match(h.text(), /Selected raw #23.*hidden by.*filter/i);
  const evicted = snapshot(6, {...next, observations:next.observations.filter(row => row.sequence !== '23')});
  projectionRevision = '6'; h.setCurrent(evicted); await h.tick();
  assert.match(h.text(), /Selected raw #23.*outside this display window/i);
  assert.doesNotMatch(h.node('SECTION', 'Raw trace pane').textContent, /Selected raw #23.*hidden by.*filter/i);
  projectionRevision = '7'; h.setCurrent(snapshot(7, next)); await h.tick();
  assert.match(h.text(), /Selected raw #23.*hidden by.*filter/i);
  await h.click('Clear CAN ID filter');
  assert.match(h.text(), /7 of 7 loaded observations/);
  assert.equal(h.props('BUTTON', 'Inspect virtual raw frame 23')['aria-pressed'], true);
  assert.equal(JSON.stringify(observed), original, 'refresh and filter preserve earlier source evidence');
  assert.ok(h.calls.slice(before).every(call => ['get_virtual_motor_workspace', 'virtual_graphics_detached', 'project_virtual_arxml'].includes(call.command)), 'filter and refresh never change run or recording');
  await h.unmount();
  console.log('virtual trace CAN ID filter passed');
})().catch(error => {console.error(error); process.exitCode = 1;});
