<?php
$a = ['k' => 'b']; ++$a['k']; var_dump($a); // refused here
echo "after\n";
