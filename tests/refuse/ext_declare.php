<?php
// A page declaring a function of an extension whp lacks, which PHP has.
function mb_strlen($s) { return 0; } // refused here
echo "never\n";
