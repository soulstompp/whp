<?php
echo "limit ", ini_get('max_execution_time'), "\n";
sleep(2);
echo "slept 2 s\n";
for ($i = 0; $i < 100000; $i++) {}
echo "ran on\n";
