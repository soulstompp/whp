<?php
// `--` on a variable not set warns twice: the second, that it does nothing, is a later step's.
echo "a\n";
$u--; // refused here
echo "b\n";
