PORTNAME=	engenho
DISTVERSION=	0.53.197
CATEGORIES=	sysutils

MAINTAINER=	meka@sys.it.com
COMMENT=	Typed, attested, Rust-native Kubernetes runtime
WWW=		https://github.com/mekanix/engenho

LICENSE=	MIT
LICENSE_FILE=	${WRKSRC}/LICENSE

RUN_DEPENDS=	podman:sysutils/podman6

USES=		cargo
USE_GITHUB=	yes
GH_ACCOUNT=	mekanix
GH_TAGNAME=	fb3b5a436a9cf9a8e45276965369ab4d8828d74f
USE_RC_SUBR=	engenho

CARGO_BUILD_ARGS=	--workspace
CARGO_INSTALL=		no
SUB_FILES=		engenho.yaml pkg-message

PLIST_DIRS=	etc/engenho/manifests.d
PLIST_FILES=	bin/cni-reference-plugin \
		bin/engenho \
		bin/engenho-cluster-config-render \
		bin/engenho-csi-localpath \
		bin/engenho-ipam \
		bin/engenho-kube-codegen \
		bin/engenho-mcp \
		etc/engenho/engenho.yaml.sample

do-install:
	${MKDIR} ${STAGEDIR}${PREFIX}/etc/engenho/manifests.d
.for binary in cni-reference-plugin engenho engenho-cluster-config-render \
	engenho-csi-localpath engenho-ipam engenho-kube-codegen engenho-mcp
	${INSTALL_PROGRAM} ${CARGO_TARGET_DIR}/${CARGO_BUILD_TARGET}/release/${binary} \
		${STAGEDIR}${PREFIX}/bin
.endfor
	${INSTALL_DATA} ${WRKDIR}/engenho.yaml \
		${STAGEDIR}${PREFIX}/etc/engenho/engenho.yaml.sample

.include <bsd.port.mk>
