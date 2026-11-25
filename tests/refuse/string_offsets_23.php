<?php
$s = 'abc'; unset($s[0]); var_dump($s);
echo "after\n";
