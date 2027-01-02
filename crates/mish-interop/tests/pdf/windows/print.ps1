# SPDX-License-Identifier: GPL-3.0-only
# A page by Microsoft Print to PDF: print.ps1 <to> <IBMPlexSans-Regular.ttf>
param([string]$to,[string]$font)
Add-Type -AssemblyName System.Drawing
$d=New-Object System.Drawing.Printing.PrintDocument
$d.PrinterSettings.PrinterName='Microsoft Print to PDF'
$d.PrinterSettings.PrintToFile=$true; $d.PrinterSettings.PrintFileName=$to
$d.DocumentName='page'; $d.PrintController=New-Object System.Drawing.Printing.StandardPrintController
$d.add_PrintPage({param($s,$e) $g=$e.Graphics; $g.PageUnit='Point'; $g.SmoothingMode='AntiAlias'
 $b=New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(40,90,170)); $g.FillEllipse($b,60,60,150,100)
 $r=New-Object System.Drawing.Drawing2D.LinearGradientBrush ((New-Object System.Drawing.PointF 250,60),(New-Object System.Drawing.PointF 400,60),[System.Drawing.Color]::Orange,[System.Drawing.Color]::DarkGreen); $g.FillRectangle($r,250,60,150,100)
 $p=New-Object System.Drawing.Pen ([System.Drawing.Color]::DarkRed),6; $p.DashStyle='Dash'; $g.DrawBezier($p,60,220,160,140,300,320,420,220)
 $t=New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(120,200,30,60)); $g.FillRectangle($t,150,100,160,90)
 $c=New-Object System.Drawing.Text.PrivateFontCollection; $c.AddFontFile($font); $f=New-Object System.Drawing.Font $c.Families[0],36; $g.DrawString('Printed page',$f,[System.Drawing.Brushes]::Black,60,300)
 $e.HasMorePages=$false})
$d.Print()
