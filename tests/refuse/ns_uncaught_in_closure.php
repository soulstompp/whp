<?php namespace A; function f() { $c = function () { throw new \Exception("c"); }; $c(); } f(); // refused here
