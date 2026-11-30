<?php
function tm(...$xs) { $xs = 5; throw new Exception("x"); } // refused here
echo "a\n";
try { tm(1, 2); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
