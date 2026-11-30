<?php
$a = [3, 1, 2];
usort($a, fn($x, $y) => $x > $y); // refused here
