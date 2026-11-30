<?php
echo "a\n";
[$a, ...$b] = [1, 2, 3]; // refused here
echo $a, "\n";
