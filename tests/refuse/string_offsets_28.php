<?php
$a = ['k' => 'ab']; $a['k'][] = 'x'; var_dump($a); // refused here
echo "after\n";
