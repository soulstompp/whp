<?php
// One generator yielding 1,000,000 strings it builds.
function strings($n) { for ($i = 0; $i < $n; $i++) { yield "s" . $i; } }
$len = 0;
foreach (strings(1000000) as $s) { $len += strlen($s); }
echo $len, "\n";
