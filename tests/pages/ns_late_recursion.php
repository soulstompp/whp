<?php
namespace A;
function r($n) { if ($n == 1) { if (true) { function strrev($s) { return "A\\strrev"; } } } return $n == 0 ? strrev("ab") : r($n - 1) . "|" . strrev("ab"); }
echo r(2), "\n";
