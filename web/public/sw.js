self.addEventListener("push", (event) => {
  const notice = event.data ? event.data.json() : { title: "Coordinate", body: "", url: "/", tag: "coordinate" };
  event.waitUntil(
    self.registration.showNotification(notice.title, {
      body: notice.body,
      tag: notice.tag,
      icon: "/icon-192.png",
      badge: "/icon-192.png",
      data: { url: notice.url },
    }),
  );
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  const address = new URL(event.notification.data?.url ?? "/", self.location.origin).href;
  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((windows) => {
      const open = windows.find((window) => window.url.startsWith(self.location.origin));
      if (open) return open.focus().then(() => open.navigate(address));
      return self.clients.openWindow(address);
    }),
  );
});
