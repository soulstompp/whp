<?php
// dl() on the command line: whp loads nothing at run time.
echo "before\n";
var_dump(dl("nope")); // refused here
