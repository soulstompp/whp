<?php
class V { public private(set) int $n = 0; }
$v = new V;
$v->n = 1; // refused here
