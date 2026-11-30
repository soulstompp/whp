<?php namespace A; class MyEx extends \Exception {} function f() { throw new MyEx("boom"); } f();
