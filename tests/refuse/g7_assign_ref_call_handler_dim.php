<?php
function val() { return 42; }
set_error_handler(function ($n, $s) { throw new Exception($s); });
$n = [];
try { $n[] =& val(); } catch (Exception $e) { echo $e->getMessage(), "\n"; } // refused here
var_dump($n);
