<?php
echo "before\n";
try { echo 5 % 0.5; } catch (DivisionByZeroError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; } // refused here
echo 5.5 % 0;
echo "never\n";
