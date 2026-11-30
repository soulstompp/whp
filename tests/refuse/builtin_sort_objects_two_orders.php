<?php
$a = [(object) ["a" => 1, "b" => 2], (object) ["b" => 1, "a" => 2]]; sort($a); // refused here
echo $a[0]->a, "\n";
