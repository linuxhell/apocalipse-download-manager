// The panel reads snapshots on demand and never polls an idle engine.
(() => {
  const el = (tag, text, cls) => {
    const e = document.createElement(tag);
    if (text != null) e.textContent = text;
    if (cls) e.className = cls;
    return e;
  };
  const tr = (pt, en, zh) => (locale === "pt-BR" ? pt : locale === "zh-CN" ? zh : en);
  const byId = (id) => document.getElementById(id);
  const modal = byId("transfer-panel"),
    body = byId("transfer-content");
  const title = () => tr("Transferências e recuperação", "Transfers and recovery", "传输与恢复");
  const translate = () => {
    byId("transfer-settings").textContent = title();
  };
  function open(heading) {
    byId("transfer-heading").textContent = heading;
    body.replaceChildren();
    if (!modal.open) modal.showModal();
  }
  const button = (label, run, cls) => {
    const b = el("button", label, cls);
    b.type = "button";
    b.onclick = async (event) => {
      event.stopPropagation();
      b.disabled = true;
      try {
        await run();
      } catch (error) {
        window.alert(String(error));
      } finally {
        b.disabled = false;
      }
    };
    return b;
  };
  function field(parent, label, value, kind = "text", hint = "") {
    const wrap = el("label", label),
      input = el("input");
    input.type = kind;
    input.placeholder = hint;
    input.autocomplete = "off";
    if (kind === "checkbox") input.checked = !!value;
    else input.value = value;
    wrap.append(input);
    parent.append(wrap);
    return input;
  }
  const row = () => el("div", null, "transfer-row");
  const note = (text) => el("p", text, "transfer-note");
  function preferences(policy, recovery) {
    open(title());
    const checks = row();
    const reserve = field(
      checks,
      tr("Reserva em disco (MiB)", "Disk reserve (MiB)", "磁盘预留 (MiB)"),
      policy.reserve_mib,
      "number",
    );
    reserve.min = 0;
    body.append(
      checks,
      note(
        tr(
          "O espaço é conferido ao iniciar cada tarefa. Zero desativa a reserva.",
          "Space is checked at task start. Zero disables the reserve.",
          "启动任务时检查空间。零表示禁用。",
        ),
      ),
    );
    const resume = field(
      body,
      tr(
        "Retomar transferências diretas interrompidas ao abrir",
        "Resume interrupted direct transfers at launch",
        "启动时恢复中断的直接传输",
      ),
      policy.resume_interrupted,
      "checkbox",
    );
    const requireHash = field(
      body,
      tr(
        "Exigir SHA-256 em downloads HTTP diretos",
        "Require SHA-256 for direct HTTP downloads",
        "直接 HTTP 下载必须提供 SHA-256",
      ),
      policy.require_sha256,
      "checkbox",
    );
    body.append(
      el("h3", tr("Servidores conhecidos", "Known servers", "已知服务器")),
      note(
        tr(
          "Use o endereço sem senha. Para SFTP, confirme a impressão digital por um canal confiável.",
          "Use a password-free address. Verify SFTP fingerprints through a trusted channel.",
          "请勿在地址中包含密码。请通过可信渠道验证 SFTP 指纹。",
        ),
      ),
    );
    const hosts = el("div"),
      servers = [];
    const canonical = (value) => {
      const u = new URL(value);
      return [u.protocol, u.hostname.toLowerCase(), u.port || "22"].join("|");
    };
    function addServer(data = { origin: "", fingerprint: "", identity: "" }) {
      const card = el("div", null, "transfer-card"),
        fields = row();
      const origin = field(
        fields,
        tr("Servidor", "Server", "服务器"),
        data.origin,
        "text",
        "sftp://host:22",
      );
      const ssh = row();
      const pin = field(
        ssh,
        tr("Impressão digital", "Fingerprint", "指纹"),
        data.fingerprint,
        "text",
        "SHA256:…",
      );
      const identity = field(ssh, tr("Chave local", "Local key", "本地密钥"), data.identity);
      identity.readOnly = true;
      ssh.append(
        button("…", async () => {
          const path = await invoke("pick_executable", { initialPath: identity.value });
          if (path) identity.value = path;
        }),
        button("×", () => {
          identity.value = "";
        }),
      );
      const refresh = () => {
        ssh.hidden = !/^sftp:/i.test(origin.value);
      };
      origin.oninput = refresh;
      refresh();
      fields.append(
        button(tr("Usar", "Use", "使用"), () => {
          const u = new URL(origin.value);
          if (!["ftp:", "ftps:", "ftpes:", "sftp:"].includes(u.protocol) || u.password || u.username)
            throw Error("FTP / FTPS / FTPES / SFTP");
          if (
            !policy.servers.some(
              (old) =>
                old.origin === origin.value &&
                old.fingerprint === pin.value &&
                old.identity === identity.value,
            )
          )
            throw Error(tr("Salve o servidor primeiro.", "Save the server first.", "请先保存服务器。"));
          modal.close();
          showDownloadDialog();
          byId("url").value = origin.value.replace(/\/+$/, "") + "/";
          byId("url").dispatchEvent(new Event("input", { bubbles: true }));
          byId("url").focus();
        }),
        button("×", () => card.remove()),
      );
      card.append(fields, ssh);
      hosts.append(card);
      servers.push({
        card,
        read: () => ({
          origin: origin.value.trim(),
          fingerprint: pin.value.trim(),
          identity: identity.value,
        }),
      });
    }
    policy.servers.forEach(addServer);
    body.append(
      hosts,
      button(tr("+ Servidor", "+ Server", "+ 服务器"), () => addServer()),
      el("h3", tr("Regras para novas tarefas", "Rules for new tasks", "新任务规则")),
      note(
        tr(
          "A primeira regra compatível vale. Use domínio exato ou extensão.",
          "First match wins. Use an exact domain or extension.",
          "采用首条匹配规则。填写完整域名或扩展名。",
        ),
      ),
    );
    const rules = [],
      list = el("div");
    function addRule(r = { host: "", extension: "", priority: 0, limit_kib: 0 }) {
      const card = row();
      const host = field(card, tr("Domínio", "Domain", "域名"), r.host, "text", "example.org");
      const ext = field(card, tr("Extensão", "Extension", "扩展名"), r.extension, "text", "zip");
      const priority = field(card, tr("Prioridade", "Priority", "优先级"), r.priority, "number");
      priority.min = -10;
      priority.max = 10;
      const cap = field(card, "KiB/s", r.limit_kib, "number");
      cap.min = 0;
      card.append(button("×", () => card.remove()));
      list.append(card);
      rules.push({
        card,
        read: () => ({
          host: host.value,
          extension: ext.value,
          priority: Number(priority.value),
          limit_kib: Number(cap.value),
        }),
      });
    }
    policy.rules.forEach(addRule);
    body.append(
      list,
      button(tr("+ Regra", "+ Rule", "+ 规则"), () => addRule()),
    );
    const active = (rows) => rows.filter((r) => r.card.isConnected).map((r) => r.read());
    const values = () => ({
      servers: active(servers),
      rules: active(rules),
      reserve_mib: Number(reserve.value),
      require_sha256: requireHash.checked,
      resume_interrupted: resume.checked,
    });
    body.append(
      el(
        "h3",
        tr("Recuperação no último início", "Last startup recovery", "上次启动恢复") +
          " · " +
          recovery.length,
      ),
    );
    for (const item of recovery)
      body.append(
        note([item.name, formatBytes(item.bytes), item.queued ? t("queued") : t("paused")].join(" · ")),
      );
    body.append(
      note(
        tr(
          "Perfis incluem regras e preferências. Servidores e chaves ficam neste computador.",
          "Profiles carry rules and preferences. Servers and keys stay on this computer.",
          "配置文件包含规则和偏好设置。服务器和密钥保留在本机。",
        ),
      ),
    );
    const footer = row();
    footer.append(
      button(tr("Importar", "Import", "导入"), async () => {
        const next = await invoke("transfer_profile", { export: null });
        if (next) preferences({ ...next, servers: active(servers) }, recovery);
      }),
      button(tr("Exportar", "Export", "导出"), () =>
        invoke("transfer_profile", { export: { ...values(), servers: [] } }),
      ),
      button(
        tr("Salvar", "Save", "保存"),
        async () => {
          const next = values();
          if (
            next.servers.some((s) =>
              policy.servers.some(
                (old) =>
                  canonical(old.origin) === canonical(s.origin) && old.fingerprint !== s.fingerprint,
              ),
            ) &&
            !confirm(
              tr(
                "A identidade SSH mudou. Confirmou a nova impressão digital?",
                "The SSH identity changed. Have you verified the new fingerprint?",
                "SSH 身份已变更。是否已验证新指纹？",
              ),
            )
          )
            return;
          await invoke("save_transfer_preferences", { policy: next });
          modal.close();
        },
        "primary",
      ),
    );
    body.append(footer);
  }
  async function diagnostics(task) {
    const { stats, capabilities } = await invoke("transfer_diagnostics", { id: task.id });
    const current = downloads.find((t) => t.id === task.id) || task;
    open(tr("Diagnóstico", "Diagnostics", "诊断"));
    body.append(
      el("strong", current.destination),
      note(
        formatBytes(current.received) +
          " / " +
          formatBytes(current.total) +
          " · " +
          formatBytes(current.download_speed) +
          "/s",
      ),
    );
    if (current.state?.failed) body.append(note(current.state.failed.message));
    if (stats) {
      const eta = stats.etaSecondsQuartiles;
      if (eta) body.append(note("ETA · " + eta.join("–") + " s (P25–P75)"));
      body.append(el("h3", tr("Segmentos", "Ranges", "分段") + " · " + stats.ranges));
      for (const [worker, r] of Object.entries(stats.lastRangeByWorker || {}))
        body.append(note("#" + worker + " · " + r.protocol + " · " + r.start + "–" + r.end));
      body.append(el("h3", tr("Novas tentativas", "Retries", "重试") + " · " + stats.retryCount));
      for (const r of stats.retries || [])
        body.append(
          note(
            ["#" + r.worker, r.reason, r.status, r.waitMs != null ? r.waitMs + " ms" : ""]
              .filter(Boolean)
              .join(" · "),
          ),
        );
      body.append(el("h3", tr("Histórico do servidor", "Server history", "服务器历史")));
      for (const [stamp, speed] of stats.originHistory || [])
        body.append(
          note(new Date(stamp * 1000).toLocaleString(locale) + " · " + formatBytes(speed) + "/s"),
        );
      if (!stats.originHistory?.length)
        body.append(note(tr("Sem amostras anteriores.", "No previous samples.", "暂无历史样本。")));
    }
    if (capabilities)
      body.append(
        note(
          ["ftp", "sftp", "bittorrent", "ed2k"]
            .filter((k) => capabilities[k]?.enabled ?? capabilities[k])
            .map((k) => k.toUpperCase())
            .join(" · "),
        ),
      );
    body.append(button(tr("Atualizar", "Refresh", "刷新"), () => diagnostics(task)));
  }
  function actions(task, key, actions) {
    if (!/^(https?|ftps?|ftpes|sftp):/i.test(task.source)) return;
    actions.append(
      button(tr("Diagnóstico", "Diagnostics", "诊断"), () => diagnostics(task), "task-action"),
    );
    if (
      ["paused", "failed"].includes(key) &&
      !task.xtreme_gid &&
      /^https?:/i.test(task.source) &&
      !task.is_live &&
      !task.metalink_descriptor &&
      !task.companion_audio_url
    ) {
      actions.append(
        button(
          tr("Renovar link", "Renew link", "更新链接"),
          async () => {
            const source = prompt(
              tr(
                "Novo link assinado para o mesmo servidor e caminho",
                "New signed link for the same origin and path",
                "相同来源和路径的新签名链接",
              ),
            );
            if (!source) return;
            await invoke("renew_download_url", { id: task.id, source: source.trim() });
            await refreshDownloads();
          },
          "task-action",
        ),
      );
    }
  }
  byId("transfer-close").onclick = () => modal.close();
  byId("transfer-settings").onclick = async () => {
    try {
      const data = await invoke("transfer_preferences");
      preferences(data.policy, data.recovery);
    } catch (e) {
      window.alert(String(e));
    }
  };
  byId("add-dialog").addEventListener("close", () => {
    byId("transfer-sha").value = "";
  });
  window.ADMTransfers = { actions, translate };
  translate();
})();
