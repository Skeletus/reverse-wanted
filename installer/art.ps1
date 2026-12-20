param($out)
Add-Type -AssemblyName System.Drawing
$b=[Drawing.Bitmap]::new(492,942)
$g=[Drawing.Graphics]::FromImage($b)
$g.Clear([Drawing.Color]::FromArgb(19,23,25))
$gold=[Drawing.Brushes]::Gold
$g.FillEllipse($gold,64,365,364,364)
$r=[Random]::new(13)
for($x=0;$x -lt 492;$x+=24){
    $g.FillRectangle([Drawing.Brushes]::Black,$x,$r.Next(450,615),25,320)
}
$g.FillPolygon([Drawing.Brushes]::DimGray,[Drawing.Point[]]@('240,607','270,607','600,942','-120,942'))
foreach($y in 630,690,810){
    $s=($y-600)/6
    $g.FillRectangle($gold,249-$s/2,$y,$s,$s*3)
}
$g.TextRenderingHint='AntiAliasGridFit'
foreach($line in @(@('NEED FOR SPEED',32,75),@('MOST',85,118),@('WANTED',64,240),@('R E M A K E',24,345))){
    $font=[Drawing.Font]::new('Arial',[single]$line[1],[Drawing.FontStyle]'Bold,Italic')
    $g.DrawString($line[0],$font,[Drawing.Brushes]::White,18,$line[2])
    $font.Dispose()
}
$b.Save("$out/road.bmp",[Drawing.Imaging.ImageFormat]::Bmp)
$g.Dispose()
$b.Dispose()
