<?php
$a = [];
echo $a['<b>&"x"'] ?? '', "\n";
$x = $a['<b>&"x"'];
$y = $a["tab\there"];
$k = "nl\nhere";
$z = $a[$k];
echo "end\n";
