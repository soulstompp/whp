<?php
set_exception_handler(function ($e) { echo "in handler\n"; throw new LogicException("again"); });
throw new Exception("first");
