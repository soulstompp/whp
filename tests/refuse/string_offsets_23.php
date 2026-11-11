<?php
$s = 'abc'; unset($s[0]); var_dump($s); // refused here
echo "after\n";
