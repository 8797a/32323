#ifndef WD_OPENVPN_BRIDGE_H
#define WD_OPENVPN_BRIDGE_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct wd_ovpn_session wd_ovpn_session;
typedef void (*wd_ovpn_notify)(void *context);
typedef struct {
    uint32_t kind;
    uint32_t code;
    uint64_t generation;
    uint32_t length;
    uint32_t mtu;
    char ipv4[48];
    char ipv6[48];
    char dns[8][48];
} wd_ovpn_event;

/* Pointers remain owned by the caller; input buffers are copied before return.
 * run has one caller. push/pop/stop may run concurrently with it. destroy must
 * follow run's return and the termination of all other calls. No exception
 * crosses this ABI. No API opens a socket or creates a system TUN. */
wd_ovpn_session *wd_ovpn_create(const uint8_t *config, size_t length,
                                    const char *remote, uint16_t port,
                                    const char *username, const char *password, const char *key_password, uint32_t disable_client_cert,
                                    wd_ovpn_notify notify, void *context);
int wd_ovpn_run(wd_ovpn_session *session);
void wd_ovpn_stop(wd_ovpn_session *session);
void wd_ovpn_destroy(wd_ovpn_session *session);
int wd_ovpn_push(wd_ovpn_session *session, uint32_t kind, uint64_t generation,
                    const uint8_t *data, size_t length);
int wd_ovpn_pop(wd_ovpn_session *session, wd_ovpn_event *event,
                   uint8_t *data, size_t capacity);
int wd_ovpn_pop_filtered(wd_ovpn_session *session, wd_ovpn_event *event,
                            uint8_t *data, size_t capacity, uint32_t mask);
size_t wd_ovpn_event_size(void);
#ifdef __cplusplus
}
#endif
#endif
