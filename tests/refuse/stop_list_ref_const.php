<?php
echo "before\n";
const FOO = [1, 2];
[&$a, $b] = FOO;
