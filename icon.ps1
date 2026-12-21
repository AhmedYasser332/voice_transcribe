Add-Type -AssemblyName System.Drawing
$sizeList=16,20,24,32,40,48,64,128,256
$stream=[IO.File]::Create((Join-Path $PSScriptRoot "src\studio.ico"))
$writer=[IO.BinaryWriter]::new($stream)
$writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]$sizeList.Count)
$offset=6+16*$sizeList.Count
$data=[IO.MemoryStream]::new()
foreach($size in $sizeList){
 $bitmap=[Drawing.Bitmap]::new($size,$size)
 $g=[Drawing.Graphics]::FromImage($bitmap)
 $g.SmoothingMode='AntiAlias'
 $g.ScaleTransform(($size/256),($size/256))
 $shape=[Drawing.Drawing2D.GraphicsPath]::new()
 $shape.AddArc(5,5,114,114,180,90);$shape.AddArc(137,5,114,114,270,90);$shape.AddArc(137,137,114,114,0,90);$shape.AddArc(5,137,114,114,90,90);$shape.CloseFigure()
 $base=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml('#201d19'))
 $g.FillPath($base,$shape)
 $edge=[Drawing.Pen]::new([Drawing.ColorTranslator]::FromHtml('#ff973f'),10)
 $g.DrawPath($edge,$shape)
 $lengths=35,92,148,72,32
 for($i=0;$i -lt 5;$i++){
 $pen=[Drawing.Pen]::new([Drawing.ColorTranslator]::FromHtml(@('#ff8735','#ffae4e','#ffdb86','#ffae4e','#ff8735')[$i]),25)
 $pen.StartCap='Round';$pen.EndCap='Round'
 $x=48+40*$i;$half=$lengths[$i]/2
 $g.DrawLine($pen,[float]$x,[float](128-$half),[float]$x,[float](128+$half));$pen.Dispose()
 }
 $before=$data.Length;$tmp=[IO.MemoryStream]::new();$bitmap.Save($tmp,[Drawing.Imaging.ImageFormat]::Png);$tmp.WriteTo($data);$tmp.Dispose()
 $writer.Write([byte]($size%256));$writer.Write([byte]($size%256));$writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]32);$writer.Write([uint32]($data.Length-$before));$writer.Write([uint32]($offset+$before))
 $shape.Dispose();$edge.Dispose();$base.Dispose();$g.Dispose();$bitmap.Dispose()
}
$data.WriteTo($stream);$writer.Dispose();$data.Dispose()