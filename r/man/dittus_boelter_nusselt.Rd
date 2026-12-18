\name{dittus_boelter_nusselt}
\alias{dittus_boelter_nusselt}
\alias{dittus_boelter_nusselt_f32}
\title{dittus_boelter_nusselt}
\description{
Tells you how well heat moves between a smooth round tube and the fluid inside it, when the flow is rough and fully developed. Use it for a quick estimate. It needs only the flow and the fluid, not the friction in the tube.
}
\usage{
dittus_boelter_nusselt(re, pr, heat_flow)
dittus_boelter_nusselt_f32(re, pr, heat_flow)
}
\arguments{
\item{re}{Input of dittus_boelter_nusselt. See the README for its unit and limits.}
\item{pr}{Input of dittus_boelter_nusselt. See the README for its unit and limits.}
\item{heat_flow}{Input of dittus_boelter_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
