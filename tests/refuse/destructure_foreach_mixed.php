<?php
echo "a\n";
foreach ([] as [$a, "k" => $b]) {} // refused here
echo "b\n";
