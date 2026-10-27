// Reproducible presentation authoring only. Uses the bundled artifact runtime,
// not application dependencies. Outputs remain ignored; no hardware is opened.
import fs from 'node:fs/promises';
import path from 'node:path';
import {createRequire} from 'node:module';
import {pathToFileURL} from 'node:url';

const [workspaceDir, buildDir, finalPath, skillDir, runtimePython] = process.argv.slice(2);
if (!runtimePython) throw new Error('Expected workspace, private build directory, final PPTX, skill directory, runtime Python');
const require = createRequire(path.join(buildDir, 'loader.cjs'));
const {Presentation, PresentationFile} = await import(pathToFileURL(require.resolve('@oai/artifact-tool')).href);
const source = JSON.parse(await fs.readFile(path.join(workspaceDir, 'docs/presentations/can-demo/deck.json'), 'utf8'));
const p = Presentation.create({slideSize:{width:1280,height:720}});
p.theme.defaultFont = 'Arial';
function text(s, value, x, y, w, h, size=30, color='#202020', bold=false, font='Arial') {
  const a=s.shapes.add({geometry:'textbox',position:{left:x,top:y,width:w,height:h},fill:'none',line:{fill:'none',width:0}});
  a.text=value; a.text.style={fontFamily:font,fontSize:size,color,bold};
}
function table(s, values, top, widths, height) {
  const t=s.tables.add({rows:values.length,columns:values[0].length,left:64,top,width:1152,height,columnWidths:widths,values});
  t.borders.assign({fill:'#D5D5D5',width:1,style:'solid'});
  for(let r=0;r<values.length;r++)for(let c=0;c<values[0].length;c++){
    const a=t.getCell(r,c); a.fill=r===0?'#E7E7E7':'#FAFAFA';
    a.text.style={fontFamily:'Arial',fontSize:25,color:'#202020',bold:r===0};
  }
}
for (const d of source.slides) {
  const s=p.slides.add(); s.background.fill=d.kind==='cover'?'#141414':'#FAFAFA';
  s.speakerNotes.text=`Source snapshot ${source.sourceRevision}.\n${d.notes}`;
  if(d.kind==='cover') {
    text(s,d.title,72,155,1136,170,68,'#FFFFFF',true);
    text(s,d.lines.join('\n'),76,375,1100,190,34,'#CCCCCC');
    continue;
  }
  text(s,d.title,64,45,1152,90,44,'#202020',true);
  if(d.kind==='steps')d.steps.forEach(([a,b],i)=>{
    text(s,a,66,165+i*112,1110,40,31,'#202020',true);
    text(s,b,96,211+i*112,1080,52,28,'#5F5F5F');
  });
  if(d.kind==='code') {
    d.groups.forEach(([a,b],i)=>{
      text(s,a,66,160+i*195,1100,44,32,'#202020',true);
      text(s,b,66,215+i*195,1110,100,31,'#202020',false,'Courier New');
    });
    text(s,d.caption,66,580,1110,52,30,'#5F5F5F');
  }
  if(d.kind==='source') {
    text(s,d.filename,66,150,1110,44,31,'#5F5F5F',true);
    text(s,d.code,66,215,1150,340,29,'#202020',false,'Courier New');
    text(s,d.caption,66,615,1150,60,27,'#5F5F5F');
  }
  if(d.kind==='traffic') {
    table(s,d.table,165,[190,230,280,452],210);
    text(s,d.subtitle,66,425,1110,42,31,'#202020',true);
    text(s,d.payload,66,480,1110,54,38,'#202020',false,'Courier New');
    text(s,d.caption,66,575,1110,74,29,'#5F5F5F');
  }
  if(d.kind==='probes') {
    table(s,d.table,155,[220,310,622],330);
    text(s,d.subtitle,66,528,1110,48,31,'#202020',true);
    text(s,d.caption,66,588,1110,46,28,'#5F5F5F');
  }
  if(d.kind==='uart') {
    const b=await fs.readFile(path.join(workspaceDir,d.image));
    s.images.add({blob:b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength),contentType:'image/png',alt:'Historical PulseView UART reply, 11 October 2026',fit:'contain',position:{left:64,top:155,width:758,height:440}});
    text(s,d.settings,850,170,360,170,30,'#202020',true);
    text(s,d.timing,850,390,360,100,30);
    text(s,d.caption,66,625,1140,50,24,'#5F5F5F');
  }
  if(d.kind==='capture') {
    const b=await fs.readFile(path.join(workspaceDir,d.image));
    s.images.add({blob:b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength),contentType:'image/png',alt:d.alt,fit:'contain',position:{left:64,top:140,width:850,height:475}});
    d.labels.forEach(([heading,body],i)=>{
      text(s,heading,940,185+i*175,280,50,30,'#202020',true);
      text(s,body,940,240+i*175,280,100,27,'#5F5F5F');
    });
    text(s,d.caption,66,635,1140,60,24,'#5F5F5F');
  }
  if(d.kind==='sequence') {
    d.lines.forEach((t,i)=>text(s,t,66,165+i*90,1130,72,31,'#202020',i===0));
    text(s,d.caption,66,625,1140,50,24,'#5F5F5F');
  }
  if(d.kind==='evidence') {
    d.groups.forEach(([a,b],i)=>{
      text(s,a,66,165+i*260,1120,52,34,'#202020',true);
      text(s,b,66,240+i*252,1120,130,31,i===0?'#202020':'#5F5F5F');
    });
  }
}
await fs.mkdir(buildDir,{recursive:true});
for(let i=0;i<p.slides.items.length;i++) {
  const png=await p.export({slide:p.slides.items[i],format:'png',scale:1});
  await fs.writeFile(path.join(buildDir,`slide-${i+1}.png`),new Uint8Array(await png.arrayBuffer()));
}
const candidatePath=path.join(buildDir,'candidate.pptx');
await (await PresentationFile.exportPptx(p)).save(candidatePath);
await fs.mkdir(path.dirname(finalPath),{recursive:true});
const {finalizePresentation}=await import(pathToFileURL(path.join(skillDir,'container_tools/artifact_tool_utils.mjs')).href);
const result=await finalizePresentation({workspaceDir,candidatePath,finalPath,pythonExecutable:runtimePython,
  integrityValidatorPath:path.join(skillDir,'container_tools/inspect_presentation_package_integrity.py'),
  layoutValidatorPath:path.join(skillDir,'container_tools/inspect_presentation_layout_geometry.py'),
  layoutArgs:['--expected-slide-size-emu','12192000,6858000','--validate-bullet-geometry','--validate-heading-fit','--require-native-table-slide','4','--require-native-table-slide','5'],
  explicitTotalSlideCount:source.slides.length,requiredNativeTableOwnerSlides:[4,5],
  fontPolicy:{basis:'design',families:['Arial','Courier New']},verifyArtifactToolImport:true,
  receiptPath:path.join(buildDir,'validation.json')});
console.log(JSON.stringify(result));
