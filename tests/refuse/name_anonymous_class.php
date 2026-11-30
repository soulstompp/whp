<?php
echo "a\n";
$o = new class { // refused here
    public $a = 1;
};
echo $o->a, "\n";
