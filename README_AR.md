<div dir="rtl">

# AgentKernel

[![CI](https://github.com/Alqudimi/agent-kernel/actions/workflows/ci.yml/badge.svg)](https://github.com/Alqudimi/agent-kernel/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/Alqudimi/agent-kernel/blob/main/LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![GitHub stars](https://img.shields.io/github/stars/Alqudimi/agent-kernel?style=social)](https://github.com/Alqudimi/agent-kernel/stargazers)
[![GitHub issues](https://img.shields.io/github/issues/Alqudimi/agent-kernel)](https://github.com/Alqudimi/agent-kernel/issues)

**محرك تشغيل آمن وعالي الأداء لوكلاء الذكاء الاصطناعي مع عزل Wasm**

A secure, high-performance runtime for AI agents with Wasm sandboxing

> بناء وصيانة [Abdulaziz Mohammed Alqudimi](https://github.com/Alqudimi) — Alqudimi Technology · abodx1234freey@gmail.com

---

## جدول المحتويات

- [نظرة عامة](#نظرة-عامة)
- [الميزات الرئيسية](#الميزات-الرئيسية)
- [كيف يعمل](#كيف-يعمل)
- [البدء السريع](#البدء-السريع)
  - [المتطلبات](#المتطلبات)
  - [التثبيت](#التثبيت)
  - [الاستخدام](#الاستخدام)
- [بنية المشروع](#بنية-المشروع)
- [التوثيق](#التوثيق)
- [المساهمة](#المساهمة)
- [الأمان](#الأمان)
- [الترخيص](#الترخيص)
- [الدعم](#الدعم)

## نظرة عامة

Secure, high-performance AI agent runtime written in Rust: Wasm-sandboxed tool execution, capability-based permissions, resource quotas, and native MCP support.

**AgentKernel** أحد مشاريع مجموعة [Alqudimi](https://github.com/Alqudimi?tab=repositories) — ذكاء اصطناعي، معالجة لغة عربية، أدوات مطورين، وهندسة قائمة على الأدلة. هذا المستودع يخدم مجال **agent-infra** وهو من نوع **library**.

**التقنيات المستخدمة:** Rust · WebAssembly · MCP

## الميزات الرئيسية

- أمان قائم على القدرات: يبدأ الوكيل بصفر صلاحيات ويُمنح الوصول صراحةً
- تنفيذ الأدوات الخارجية داخل بيئة WebAssembly معزولة تماماً
- حصص موارد دقيقة تتتبع التوكنات والذاكرة لمنع التكاليف غير المتوقعة
- تكامل أصيل مع بروتوكول MCP لتوسيع قدرات الوكلاء بأمان
- إدارة كاملة لدورة حياة الوكلاء بلغة Rust

## كيف يعمل

Layered runtime: the kernel manages agent lifecycle, a capability layer grants access to files/network/tools explicitly, and tool execution happens inside a Wasm sandbox with quotas enforced per agent. MCP support lets agents discover and call external tools without escaping the sandbox.

## البدء السريع

### المتطلبات

- أدوات Rust المستقرة (يُنصح بـrustup)
- كارجو (يأتي مع Rust)

### التثبيت

```bash
git clone https://github.com/Alqudimi/agent-kernel.git
cd agent-kernel
cargo build --release
```

### الاستخدام

```bash
cargo run
```

## بنية المشروع

| المسار | الغرض |
|---|---|
| `src/` | Core runtime modules (kernel, capabilities, scheduler) |
| `tests/` | Rust integration and unit tests |
| `Cargo.toml` | Package manifest and dependencies |

## التوثيق

| المستند | اللغة | الغرض |
|---|---|---|
| [README_AR.md](README_AR.md) | العربية | هذا الملف — الدليل العربي الشامل |
| [README.md](README.md) | English | Project overview in English |
| [docs/GUIDE_AR.md](docs/GUIDE_AR.md) | العربية | الدليل الكامل خطوة بخطوة |
| [docs/GUIDE.md](docs/GUIDE.md) | English | Complete step-by-step guide |
| [docs/FAQ.md](docs/FAQ.md) | عربي + English | الأسئلة الشائعة |
| [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | عربي + English | حل المشاكل الشائعة |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | English | تصميم النظام |
| [docs/SETUP.md](docs/SETUP.md) | English | التهيئة التفصيلية |
| [CONTRIBUTING.md](CONTRIBUTING.md) | English | دليل المساهمة |
| [SECURITY.md](SECURITY.md) | English | سياسة الأمان |

## المساهمة

المساهمات مرحب بها! اقرأ [CONTRIBUTING.md](CONTRIBUTING.md) لمعرفة سير العمل والمعايير. نُقدّر بشكل خاص مساهمات التوثيق بالعربية والإنجليزية معاً.

1. اعمل Fork للمستودع
2. أنشئ فرعاً (`git checkout -b feature/amazing`)
3. ارفع تغييراتك (`git commit -m "إضافة: ميزة رائعة"`)
4. ادفع الفرع (`git push origin feature/amazing`)
5. افتح Pull Request

## الأمان

وجدت مشكلة أمنية؟ اقرأ [SECURITY.md](SECURITY.md) — أبلغ عنها بشكل خاص فقط، وليس عبر المشاكل العامة.

## الترخيص

مرخص بموجب **رخصة MIT** — راجع [LICENSE](LICENSE) للنص الكامل.

```
MIT License — Copyright (c) 2026 Abdulaziz Mohammed Alqudimi
```

## الدعم

- 📖 راجع [التوثيق](#التوثيق) و[الأسئلة الشائعة](docs/FAQ.md) أولاً
- 🐛 [افتح مشكلة](../../issues/new/choose) للأخطاء أو طلبات الميزات
- 📧 راسل المشرف: abodx1234freey@gmail.com
- ⭐ امنح المستودع نجمة إذا ساعدك

---

**[⬆ العودة للأعلى](#readme)**

صُنع بـ ❤️ بواسطة [Abdulaziz Mohammed Alqudimi](https://github.com/Alqudimi) · [Alqudimi Technology](https://github.com/Alqudimi)

</div>
