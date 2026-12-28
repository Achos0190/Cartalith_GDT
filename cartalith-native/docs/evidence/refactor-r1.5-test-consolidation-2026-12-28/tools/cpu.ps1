param($exe,$cwd,$filter)
$p=[Diagnostics.Process]::new(); $p.StartInfo.FileName=$exe; $p.StartInfo.Arguments="$filter --test-threads 5"; $p.StartInfo.WorkingDirectory=$cwd; $p.StartInfo.UseShellExecute=$false; $p.StartInfo.RedirectStandardOutput=$true; $p.StartInfo.RedirectStandardError=$true
$pk=0; $t=[Diagnostics.Stopwatch]::StartNew(); [void]$p.Start(); $e=$p.StandardError.ReadToEndAsync(); $oo=$p.StandardOutput.ReadToEndAsync(); while(-not $p.WaitForExit(200)){$p.Refresh(); $pk=[Math]::Max($pk,$p.WorkingSet64)}; $o=$oo.Result; $p.WaitForExit()
"{0}  wall {1:n1} s  cpu {2:n0} s  peak {3:n0} MB  {4}" -f (Split-Path $exe -Leaf),$t.Elapsed.TotalSeconds,$p.TotalProcessorTime.TotalSeconds,($pk/1MB),(($o -split "`n")|sls 'test result')
