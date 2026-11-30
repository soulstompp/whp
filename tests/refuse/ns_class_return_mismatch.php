<?php namespace A; function f(): Countable { return new \ArrayObject; } f(); // refused here
