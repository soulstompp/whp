<?php
function r($d) { static $v = r2($d); return $v; }
function r2($d) { echo "[r2 $d]"; if ($d > 0) { return r($d - 1) . "+"; } return "base"; }
echo r(2), "\n";
echo r(5), "\n";
