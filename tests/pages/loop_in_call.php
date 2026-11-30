<?php
// The loop gens_long runs in a generator, run inside one call.
function strings($n) { $len = 0; for ($i = 0; $i < $n; $i++) { $s = "s" . $i; $len += strlen($s); } return $len; }
echo strings(1000000), "\n";
