<?php
echo "a\n";
foreach ([1, null, "s"] as [$a]) var_dump($a); // refused here
echo "b\n";
