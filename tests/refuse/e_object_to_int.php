<?php
class A {}
var_dump((int) new A); // refused here
var_dump((float) new A);
var_dump(intval(new A));
echo "after\n";
