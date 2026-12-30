# Changes from handy-recorder 0.1.2

A copy of [handy-recorder](https://github.com/handy-computer/handy-recorder)
0.1.2 (MIT, see `LICENSE`) with these additions:

- `RecorderConfig::start_paused`: build the stream without running it.
- `Recorder::pause` and `Recorder::resume`: turn the microphone off and on
  without rebuilding the stream, which is the slow part of opening it.
- `default_input_device_id`: the default device's ID, without listing every
  device.
