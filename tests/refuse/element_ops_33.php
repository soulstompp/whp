<?php
function f($p) { $p['x'] *= 2; return $p; } f(['y' => 1]); // refused here
