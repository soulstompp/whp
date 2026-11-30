<?php
echo "a\n";
$b = [];
foreach ([1, 2] as $b[0]) { // refused here
    echo $b[0], "\n";
}
