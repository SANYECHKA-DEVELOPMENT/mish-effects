// SPDX-License-Identifier: GPL-3.0-only
// Writes PDF files by hand, with what the programs at hand do not write:
// node make.mjs <folder>
import fs from 'fs'; import zlib from 'zlib';
const out=process.argv[2];
function pdf(name,{content,res='',objs=[],page='',cat='',pages=1,box='0 0 240 180'}){
  // 1 catalog, 2 pages, 3 page, 4 content, 5.. objs
  const all=[`<</Type/Catalog/Pages 2 0 R${cat}>>`,`<</Type/Pages/Kids[3 0 R${Array.from({length:pages-1},(_,i)=>` ${5+objs.length+i} 0 R`).join('')}]/Count ${pages}>>`,`<</Type/Page/Parent 2 0 R/MediaBox[${box}]/Resources<<${res}>>/Contents 4 0 R${page}>>`,{d:'',s:content},...objs,...Array(pages-1).fill(`<</Type/Page/Parent 2 0 R/MediaBox[0 0 50 50]>>`)];
  const parts=[Buffer.from('%PDF-1.7\n%\xe2\xe3\xcf\xd3\n','latin1')];let at=parts[0].length;const pos=[];
  const put=b=>{b=Buffer.isBuffer(b)?b:Buffer.from(b,'latin1');parts.push(b);at+=b.length};
  all.forEach((o,i)=>{pos.push(at);put(`${i+1} 0 obj\n`);if(typeof o==='string')put(o);else{const s=Buffer.isBuffer(o.s)?o.s:Buffer.from(o.s,'latin1');put(`<<${o.d}/Length ${s.length}>>stream\n`);put(s);put('\nendstream')}put('\nendobj\n')});
  const x=at;put(`xref\n0 ${all.length+1}\n0000000000 65535 f \n${pos.map(p=>String(p).padStart(10,'0')+' 00000 n \n').join('')}trailer<</Size ${all.length+1}/Root 1 0 R>>\nstartxref\n${x}\n%%EOF\n`);
  fs.writeFileSync(`${out}/${name}.pdf`,Buffer.concat(parts));
}
// Layers with names, one of them hidden, a layer that ends inside a clip, a stroke with a leaning pen.
pdf('layers',{cat:'/OCProperties<</OCGs[5 0 R 6 0 R 7 0 R]/D<</Order[5 0 R 6 0 R 7 0 R]/OFF[7 0 R]>>>>',
 res:'/Properties<</MC0 5 0 R/MC1 6 0 R/MC2 7 0 R>>',
 objs:['<</Type/OCG/Name(Background)>>','<</Type/OCG/Name<FEFF041704320435043704340430>>>','<</Type/OCG/Name(Hidden)>>'],
 content:`/OC /MC0 BDC q 0 0 240 180 re W n 0.9 0.95 1 rg 0 0 240 180 re f 0.2 0.5 0.3 rg 0 0 240 40 re f Q EMC
/OC /MC1 BDC q 20 50 200 100 re W n 1 0.7 0 rg 0.6 0.2 0 RG 4 w 1 j 120 160 m 140 110 l 190 110 l 150 80 l 165 30 l 120 60 l 75 30 l 90 80 l 50 110 l 100 110 l h B EMC Q
/OC /MC2 BDC 1 0 0 rg 0 0 240 180 re f EMC
q 3 0 0.5 1 30 10 cm 3 w 0 0 m 20 20 l 40 0 l S Q
q 0.5 0 0.4 RG 2 w [10 4 2 4] 3 d 1 J 10 170 m 230 170 l S Q`});
// Meshes and formulas.
const f2='/FunctionType 2/Domain[0 1]/N 1';
const coons=(()=>{const b=[0];const p=(x,y)=>{const X=Math.round(x/240*65535),Y=Math.round(y/180*65535);b.push(X>>8,X&255,Y>>8,Y&255)};
 [[130,100],[120,120],[140,145],[130,165],[160,175],[190,155],[220,165],[230,145],[210,120],[220,100],[190,90],[160,110]].forEach(q=>p(...q));
 b.push(255,220,0, 255,0,80, 0,80,255, 0,200,120);return Buffer.from(b)})();
pdf('meshes',{res:'/Shading<</S2 5 0 R>>',objs:[
 {d:'/ShadingType 6/ColorSpace/DeviceRGB/BitsPerCoordinate 16/BitsPerComponent 8/BitsPerFlag 8/Decode[0 240 0 180 0 1 0 1 0 1]',s:coons}],
 content:`/S2 sh`});
// Gradients of every kind that has a counterpart, in CMYK too.
const st=`<</FunctionType 3/Domain[0 1]/Bounds[0.3 0.7]/Encode[0 1 0 1 0 1]/Functions[<<${f2}/C0[1 0 0]/C1[1 1 0]>><<${f2}/C0[1 1 0]/C1[0 0.6 0.2]>><<${f2}/C0[0 0.6 0.2]/C1[0 0.1 0.7]>>]>>`;
pdf('shadings',{res:'/Shading<</A 5 0 R/B 6 0 R/C 7 0 R/D 8 0 R>>/Pattern<</P 9 0 R>>',objs:[
 `<</ShadingType 2/ColorSpace/DeviceRGB/Coords[20 0 110 0]/Function ${st}/Extend[true true]>>`,
 `<</ShadingType 2/ColorSpace/DeviceRGB/Coords[140 0 200 60]/Function ${st}/Extend[false false]>>`,
 `<</ShadingType 3/ColorSpace/DeviceRGB/Coords[60 130 0 60 130 35]/Function ${st}/Extend[true false]>>`,
 `<</ShadingType 3/ColorSpace/DeviceRGB/Coords[180 130 0 180 130 40]/Function<<${f2}/C0[1 1 1]/C1[0.1 0.4 0.8]>>/Extend[true true]>>`,
 `<</PatternType 2/Shading<</ShadingType 2/ColorSpace/DeviceRGB/Coords[0 0 50 0]/Function ${st}/Extend[true true]>>/Matrix[1 0.5 -0.5 1 130 20]>>`],
 content:`q 10 10 100 30 re W n /A sh Q q 10 50 100 30 re W n /B sh Q q 120 5 110 75 re W n /B sh Q q 10 90 100 80 re W n /C sh Q q 130 90 100 80 re W n /D sh Q /Pattern CS /P SCN 6 w 130 20 m 160 70 l 190 20 l 220 70 l S`});
// Soft masks, groups, blending.
pdf('masks',{res:'/ExtGState<</M1 5 0 R/M2 6 0 R/N<</SMask/None>>/H<</ca 0.5/CA 0.5>>/X<</BM/Multiply>>/Y<</BM/Screen>>>>/XObject<</G1 7 0 R/G2 8 0 R/G3 9 0 R>>',objs:[
 '<</SMask<</S/Luminosity/G 7 0 R>>>>','<</SMask<</S/Alpha/G 8 0 R>>>>',
 {d:`/Type/XObject/Subtype/Form/BBox[0 0 240 180]/Group<</S/Transparency/CS/DeviceGray>>/Resources<</Shading<</S<</ShadingType 2/ColorSpace/DeviceGray/Coords[10 0 110 0]/Function<<${f2}/C0[0]/C1[1]>>/Extend[true true]>>>>>>`,s:'q 10 100 100 70 re W n /S sh Q'},
 {d:'/Type/XObject/Subtype/Form/BBox[0 0 240 180]/Group<</S/Transparency/CS/DeviceRGB>>/Resources<</ExtGState<</H<</ca 0.4>>>>>>',s:'0 g 130 100 45 70 re f /H gs 175 100 55 70 re f'},
 {d:'/Type/XObject/Subtype/Form/BBox[0 0 240 180]/Group<</S/Transparency/I true>>',s:'1 0 0 rg 20 20 50 50 re f 0 0 1 rg 45 35 50 50 re f'}],
 content:`q /M1 gs 0 0.3 0.8 rg 10 100 100 70 re f Q q /M2 gs 0.8 0.1 0.3 rg 130 100 100 70 re f Q q /H gs /G3 Do Q
 1 0.8 0 rg 130 15 60 50 re f q /X gs 0 0.7 0.9 rg 160 30 60 50 re f Q q /Y gs 0.5 0.1 0.1 rg 140 20 15 30 re f Q`});
// Patterns: with colours, without, leaning, with gaps, and tiles over each other.
pdf('tiles',{res:'/Pattern<</A 5 0 R/B 6 0 R/C 7 0 R/D 8 0 R>>/ColorSpace<</CS[/Pattern/DeviceRGB]>>',objs:[
 {d:'/PatternType 1/PaintType 1/TilingType 1/BBox[0 0 12 12]/XStep 12/YStep 12/Resources<<>>',s:'0.9 0.9 1 rg 0 0 12 12 re f 0.8 0.2 0 rg 2 2 5 5 re f'},
 {d:'/PatternType 1/PaintType 2/TilingType 1/BBox[0 0 10 10]/XStep 10/YStep 10/Resources<<>>/Matrix[0.8 0.6 -0.6 0.8 0 0]',s:'0 0 4 10 re f'},
 {d:'/PatternType 1/PaintType 1/TilingType 1/BBox[0 0 10 10]/XStep 15/YStep 20/Resources<<>>/Matrix[1 0 0 1 3 3]',s:'0 0.5 0.3 rg 0 0 20 20 re f'},
 {d:'/PatternType 1/PaintType 1/TilingType 1/BBox[0 0 16 16]/XStep 10/YStep 10/Resources<<>>',s:'0.2 0.2 0.7 RG 1 w 1.5 1.5 13 13 re S'}],
 content:`/Pattern cs /A scn 10 100 100 70 re f /CS cs 0.1 0.5 0.2 /B scn 180 135 m 230 100 l 130 100 l h f 0.7 0 0.4 /B scn 130 140 100 30 re f /Pattern cs /C scn 10 10 100 80 re f /D scn 130 10 100 80 re f`});
// Pictures: leaning, with a mask of fewer pixels, a stencil, and one of indexed colours.
const pic=(w,h,f)=>{const b=Buffer.alloc(w*h*3);for(let y=0;y<h;y++)for(let x=0;x<w;x++)f(x/w,y/h).forEach((v,i)=>b[(y*w+x)*3+i]=v*255);return zlib.deflateSync(b)};
const gray=(w,h,f)=>{const b=Buffer.alloc(w*h);for(let y=0;y<h;y++)for(let x=0;x<w;x++)b[y*w+x]=255*f(x/w,y/h);return zlib.deflateSync(b)};
pdf('pictures',{res:'/XObject<</I 5 0 R/J 6 0 R/S 8 0 R>>',objs:[
 {d:'/Type/XObject/Subtype/Image/Width 80/Height 60/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/FlateDecode',s:pic(80,60,(x,y)=>[x,y,0.5+0.5*Math.sin(x*6)])},
 {d:'/Type/XObject/Subtype/Image/Width 80/Height 60/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/FlateDecode/SMask 7 0 R',s:pic(80,60,(x,y)=>[1-x*0.5,0.3,y])},
 {d:'/Type/XObject/Subtype/Image/Width 40/Height 30/ColorSpace/DeviceGray/BitsPerComponent 8/Filter/FlateDecode',s:gray(40,30,(x,y)=>Math.max(0,1-2*Math.hypot(x-.5,y-.5)))},
 {d:'/Type/XObject/Subtype/Image/Width 64/Height 64/ImageMask true/BitsPerComponent 1',s:Buffer.from([...Array(512)].map((_,i)=>{let v=0;for(let b=0;b<8;b++){const x=(i%8)*8+b-31.5,y=(i>>3)-31.5;v=v*2+(Math.hypot(x,y)<28&&Math.hypot(x,y)>14?0:1)}return v}))}],
 content:`q 80 0 0 60 10 110 cm /I Do Q q 70 20 -20 50 140 105 cm /I Do Q q 0.9 1 0.8 rg 10 10 100 80 re f Q q 90 0 0 70 15 15 cm /J Do Q q 0.7 0 0.2 rg 64 0 0 64 150 20 cm /S Do Q`});
// A turned page with a crop, several pages.
pdf('turned',{page:'/CropBox[20 10 220 170]/Rotate 90',pages:3,content:`0.95 g 0 0 240 180 re f 1 0 0 rg 30 20 60 40 re f 0 0.5 0 rg 150 120 m 210 120 l 180 160 l h f 0 0 1 RG 3 w 20 10 200 160 re S`});
// Letters of a font that every viewer has, letters the file draws itself, a clip of letters.
pdf('letters',{res:'/Font<</T 5 0 R>>',objs:[
 '<</Type/Font/Subtype/Type3/FontBBox[0 0 10 10]/FontMatrix[0.1 0 0 0.1 0 0]/CharProcs<</a 6 0 R/b 7 0 R>>/Encoding<</Differences[97/a/b]>>/FirstChar 97/LastChar 98/Widths[11 11]/Resources<<>>>>',
 {d:'',s:'11 0 0 0 10 10 d1 0 0 10 10 re f'},{d:'',s:'11 0 d0 0.9 0.5 0 rg 5 10 m 10 0 l 0 0 l h f'}],
 content:`BT 0.1 0.2 0.5 rg /T 24 Tf 15 130 Td (abab) Tj ET BT 0.7 0 0.3 rg /T 60 Tf 15 40 Td [(a) -200 (b)] TJ ET`});
