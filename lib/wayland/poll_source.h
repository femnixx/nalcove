#pragma once

#include <functional>
#include <cstdint>

namespace notch::wayland {

class PollSource {
public:
    virtual ~PollSource() = default;

    // File descriptor to poll (or -1 if none).
    virtual int fd() const = 0;

    // Events we are interested in (bitmask of POLLIN/POLLOUT/POLLERR/POLLHUP).
    virtual short events() const = 0;

    // Called when the fd is ready. Returns false to remove the source.
    virtual bool dispatch(short revents) = 0;

    // Optional timer callback invoked each loop iteration.
    virtual void tick() {}
};

} // namespace notch::wayland
