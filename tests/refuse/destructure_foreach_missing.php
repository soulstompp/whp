<?php
echo "a\n";
foreach ([[1]] as [$a, $b]) var_dump($b); // refused here
echo "b\n";
