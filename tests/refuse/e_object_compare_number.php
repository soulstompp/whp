<?php
class H { public $v = 0; }
var_dump(new H == 1); // refused here
var_dump(new H == 0.0);
var_dump(new H < 5);
var_dump(new H == "1");
