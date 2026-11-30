<?php
$e = new Random\Engine\Xoshiro256StarStar(1);
echo bin2hex($e->generate()), "\n"; // refused here
