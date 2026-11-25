<?php
echo "before\n";
$x = new Later; // refused here
class Later extends Base {}
class Base {}
