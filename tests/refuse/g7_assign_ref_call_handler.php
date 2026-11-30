<?php
function val() { return 42; }
set_error_handler(function ($n, $s) { throw new Exception($s); });
$x = 1;
try { $x =& val(); } catch (Exception $e) { echo $e->getMessage(), "\n"; } // refused here
var_dump($x);
