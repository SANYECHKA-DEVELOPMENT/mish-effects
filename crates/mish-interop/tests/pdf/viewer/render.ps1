# SPDX-License-Identifier: GPL-3.0-only
# Pages as the PDF viewer of Windows draws them, eight times as large: render.ps1 <from> <to>
param([string]$from,[string]$to)
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null=[Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
$null=[Windows.Data.Pdf.PdfDocument,Windows.Data.Pdf,ContentType=WindowsRuntime]
$null=[Windows.Storage.Streams.InMemoryRandomAccessStream,Windows.Storage.Streams,ContentType=WindowsRuntime]
$m=[System.WindowsRuntimeSystemExtensions].GetMethods()
$op=($m|?{$_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'})[0]
$ac=($m|?{$_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction'})[0]
function W($t,$r){$k=$op.MakeGenericMethod($r).Invoke($null,@($t));$k.Wait(20000)|Out-Null;$k.Result}
Get-ChildItem $from -Filter *.pdf | %{
 try{
 $f=W ([Windows.Storage.StorageFile]::GetFileFromPathAsync($_.FullName)) ([Windows.Storage.StorageFile])
 $d=W ([Windows.Data.Pdf.PdfDocument]::LoadFromFileAsync($f)) ([Windows.Data.Pdf.PdfDocument])
 $p=$d.GetPage(0)
 $o=New-Object Windows.Data.Pdf.PdfPageRenderOptions
 $b=$p.Dimensions.CropBox
 $w=$b.Width;$h=$b.Height; if($p.Rotation -eq 'Rotate90' -or $p.Rotation -eq 'Rotate270'){$w,$h=$h,$w}
 $o.DestinationWidth=[uint32][math]::Ceiling($w*0.75-0.001)*8;$o.DestinationHeight=[uint32][math]::Ceiling($h*0.75-0.001)*8
 $s=New-Object Windows.Storage.Streams.InMemoryRandomAccessStream
 $ac.Invoke($null,@($p.RenderToStreamAsync($s,$o))).Wait(20000)|Out-Null
 $r=[System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($s.GetInputStreamAt(0))
 $out=[IO.File]::Create((Join-Path $to ($_.BaseName+'.png')));$r.CopyTo($out);$out.Close()
 "$($_.BaseName) $($d.PageCount) $w x $h"
 }catch{"$($_.Name): $_"}
}
